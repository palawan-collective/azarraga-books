//! Hash-chained, append-only audit log (docs/API.md; AGENTS.md).
//!
//! Every event is canonical JSON (serde_json's map is a BTreeMap, so keys
//! sort — deterministic bytes). `hash = SHA-256(prev_hash || canonical)`,
//! genesis `prev_hash` is `"0"`. The database rejects UPDATE/DELETE on
//! `audit_events` (migration trigger). `verify` recomputes the chain;
//! `export` writes JSON Lines for offline checking.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Row, Transaction};

use crate::error::AppError;
use crate::state::{new_id, now_rfc3339};

pub const GENESIS_HASH: &str = "0";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuditActor {
    pub kind: String,
    pub user_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: String,
    pub at: String,
    pub actor: AuditActor,
    pub command: String,
    pub outcome: String,
    pub objects: Vec<String>,
    pub detail: Option<serde_json::Value>,
}

impl AuditEvent {
    /// An allowed event by a signed-in person.
    pub fn allowed(user_id: &str, command: &str, objects: Vec<String>) -> Self {
        Self {
            id: new_id(),
            at: now_rfc3339(),
            actor: AuditActor {
                kind: "person".to_string(),
                user_id: user_id.to_string(),
            },
            command: command.to_string(),
            outcome: "allowed".to_string(),
            objects,
            detail: None,
        }
    }

    pub fn with_detail(mut self, detail: serde_json::Value) -> Self {
        self.detail = Some(detail);
        self
    }
}

/// Canonical bytes: compact JSON with sorted keys (BTreeMap) and plain
/// integers. The same event always produces the same bytes.
fn canonical(event: &AuditEvent) -> Result<String, AppError> {
    Ok(serde_json::to_string(&serde_json::to_value(event)?)?)
}

fn chain_hash(prev_hash: &str, canonical: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(prev_hash.as_bytes());
    hasher.update(canonical.as_bytes());
    hex::encode(hasher.finalize())
}

async fn append_with_head(
    exe: &mut Transaction<'_, Postgres>,
    event: &AuditEvent,
) -> Result<(i64, String), AppError> {
    // FOR UPDATE serializes concurrent appenders on the current head.
    // sqlx 0.8: Executor is implemented for the inner connection, so the
    // transaction is dereferenced twice (`&mut **exe`).
    let head: Option<(i64, String)> =
        sqlx::query("SELECT seq, hash FROM audit_events ORDER BY seq DESC LIMIT 1 FOR UPDATE")
            .fetch_optional(&mut **exe)
            .await?
            .map(|row| -> Result<(i64, String), sqlx::Error> {
                Ok((row.try_get("seq")?, row.try_get("hash")?))
            })
            .transpose()?;
    let (seq, prev_hash) = match head {
        Some((s, h)) => (s + 1, h),
        None => (1, GENESIS_HASH.to_string()),
    };
    let canon = canonical(event)?;
    let hash = chain_hash(&prev_hash, &canon);
    sqlx::query(
        "INSERT INTO audit_events (seq, prev_hash, hash, event, at) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(seq)
    .bind(&prev_hash)
    .bind(&hash)
    .bind(serde_json::to_value(event)?)
    .bind(&event.at)
    .execute(&mut **exe)
    .await?;
    Ok((seq, hash))
}

/// Append in its own transaction (handlers outside a ledger batch).
/// Retries the rare empty-table seq race.
pub async fn append(pool: &PgPool, event: &AuditEvent) -> Result<(i64, String), AppError> {
    for _ in 0..3 {
        let mut tx = pool.begin().await?;
        let outcome = append_with_head(&mut tx, event).await;
        match outcome {
            Ok(res) => {
                tx.commit().await?;
                return Ok(res);
            }
            Err(AppError::Database(db_err)) if crate::error::is_unique_violation(&db_err) => {
                // seq race: roll back and retry against the new head.
                let _ = tx.rollback().await;
                continue;
            }
            Err(err) => return Err(err),
        }
    }
    Err(AppError::Conflict(
        "audit chain contention; retry".to_string(),
    ))
}

/// Append inside the caller's transaction (ledger postings keep the
/// audit event and the change atomic).
pub async fn append_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    event: &AuditEvent,
) -> Result<(i64, String), AppError> {
    append_with_head(tx, event).await
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verified {
    pub events: i64,
    pub head_seq: i64,
    pub head_hash: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    #[error("audit chain broken at seq {seq}: {kind}")]
    Broken { seq: i64, kind: String },
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("serialization error")]
    Serialize(#[from] serde_json::Error),
}

/// Verify the whole chain offline-style: seq gapless, prev_hash linked,
/// hash recomputed from the stored event's canonical bytes.
pub async fn verify(pool: &PgPool) -> Result<Verified, AuditError> {
    let rows = sqlx::query("SELECT seq, prev_hash, hash, event FROM audit_events ORDER BY seq")
        .fetch_all(pool)
        .await?;
    let mut prev_hash = GENESIS_HASH.to_string();
    let mut expect_seq: i64 = 1;
    for row in &rows {
        let seq: i64 = row.try_get("seq").map_err(AuditError::Database)?;
        let stored_prev: String = row.try_get("prev_hash").map_err(AuditError::Database)?;
        let stored_hash: String = row.try_get("hash").map_err(AuditError::Database)?;
        let event_value: serde_json::Value = row.try_get("event").map_err(AuditError::Database)?;
        let event: AuditEvent = serde_json::from_value(event_value)?;
        if seq != expect_seq {
            return Err(AuditError::Broken {
                seq,
                kind: "seq_gap".to_string(),
            });
        }
        if stored_prev != prev_hash {
            return Err(AuditError::Broken {
                seq,
                kind: if seq == 1 {
                    "bad_genesis"
                } else {
                    "broken_link"
                }
                .to_string(),
            });
        }
        let canon = serde_json::to_string(&serde_json::to_value(&event)?)?;
        let recomputed = chain_hash(&stored_prev, &canon);
        if recomputed != stored_hash {
            return Err(AuditError::Broken {
                seq,
                kind: "hash_mismatch".to_string(),
            });
        }
        prev_hash = stored_hash;
        expect_seq += 1;
    }
    Ok(Verified {
        events: rows.len() as i64,
        head_seq: if rows.is_empty() { 0 } else { expect_seq - 1 },
        head_hash: prev_hash,
    })
}

/// Export the chain as JSON Lines: `{"event":…,"hash":…,"prev_hash":…}`.
pub async fn export(pool: &PgPool) -> Result<Vec<u8>, AppError> {
    let rows = sqlx::query("SELECT seq, prev_hash, hash, event FROM audit_events ORDER BY seq")
        .fetch_all(pool)
        .await?;
    let mut out = Vec::new();
    for row in &rows {
        let event: serde_json::Value = row.try_get("event")?;
        let hash: String = row.try_get("hash")?;
        let prev_hash: String = row.try_get("prev_hash")?;
        let line = serde_json::json!({ "event": event, "hash": hash, "prev_hash": prev_hash });
        out.extend_from_slice(serde_json::to_string(&line)?.as_bytes());
        out.push(b'\n');
    }
    Ok(out)
}
