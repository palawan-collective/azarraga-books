//! Configuration, ids, time helpers and the shared application state.

use std::path::PathBuf;

use sqlx::PgPool;

use crate::auth::LoginLimiter;
use crate::error::AppError;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub listen_addr: String,
    pub data_dir: PathBuf,
    /// Bootstrap owner (created only when the users table is empty).
    pub owner_email: Option<String>,
    pub owner_password: Option<String>,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://postgres@127.0.0.1:5433/azarraga_dev".to_string()),
            listen_addr: std::env::var("LISTEN_ADDR")
                .unwrap_or_else(|_| "127.0.0.1:3000".to_string()),
            data_dir: std::env::var("DATA_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("./data")),
            owner_email: std::env::var("AZARRAGA_OWNER_EMAIL").ok(),
            owner_password: std::env::var("AZARRAGA_OWNER_PASSWORD").ok(),
        }
    }
}

/// Fresh ULID-like id (server-assigned).
pub fn new_id() -> String {
    ulid::Ulid::new().to_string()
}

// ── Time helpers (std only; ISO-8601 UTC) ────────────────────────────────────

fn epoch_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Civil (year, month, day) from days since the UNIX epoch —
/// Howard Hinnant's `civil_from_days` algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// RFC 3339 / ISO-8601 UTC datetime for a UNIX-epoch second count.
fn rfc3339_from_secs(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    let (hh, mm, ss) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

/// Current UTC time, RFC 3339 (ISO-8601).
pub fn now_rfc3339() -> String {
    rfc3339_from_secs(epoch_secs())
}

/// RFC 3339 UTC timestamp `secs` seconds from now (session expiry).
pub fn rfc3339_from_now(secs: i64) -> String {
    rfc3339_from_secs(epoch_secs() + secs)
}

/// Current UTC date, `YYYY-MM-DD`.
pub fn today() -> String {
    rfc3339_from_secs(epoch_secs())
        .get(..10)
        .unwrap_or("1970-01-01")
        .to_string()
}

/// Current UTC year (for document numbering).
pub fn current_year() -> i32 {
    civil_from_days(epoch_secs().div_euclid(86400)).0 as i32
}

/// Current UTC month, `YYYY-MM`.
pub fn current_month() -> String {
    rfc3339_from_secs(epoch_secs())
        .get(..7)
        .unwrap_or("1970-01")
        .to_string()
}

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
    pub login_limiter: LoginLimiter,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config) -> Self {
        Self {
            pool,
            config,
            login_limiter: LoginLimiter::default(),
        }
    }
}

/// Creates the bootstrap owner when (and only when) the users table is
/// empty and `AZARRAGA_OWNER_EMAIL` + `AZARRAGA_OWNER_PASSWORD` are set.
/// The password is hashed with Argon2id; the plaintext never stays in
/// memory longer than the insert.
pub async fn bootstrap_owner(pool: &PgPool, config: &Config) -> Result<(), AppError> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    if count > 0 {
        return Ok(());
    }
    let (Some(email), Some(password)) = (&config.owner_email, &config.owner_password) else {
        tracing::warn!(
            "no users and no AZARRAGA_OWNER_EMAIL/AZARRAGA_OWNER_PASSWORD; skipping bootstrap"
        );
        return Ok(());
    };
    let hash = crate::auth::hash_password(password)?;
    sqlx::query(
        "INSERT INTO users (id, email, name, password_hash, role, active, created_at) \
         VALUES ($1, $2, $3, $4, 'owner', TRUE, $5)",
    )
    .bind(new_id())
    .bind(email)
    .bind("Owner")
    .bind(hash)
    .bind(now_rfc3339())
    .execute(pool)
    .await?;
    tracing::info!("bootstrap owner created");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_formats_known_instants() {
        assert_eq!(rfc3339_from_secs(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_from_secs(946_684_800), "2000-01-01T00:00:00Z");
        assert_eq!(rfc3339_from_secs(1_767_225_600), "2026-01-01T00:00:00Z");
    }

    #[test]
    fn helpers_produce_iso_shapes() {
        assert_eq!(today().len(), 10);
        assert_eq!(current_month().len(), 7);
        assert!(current_year() >= 2026);
    }
}
