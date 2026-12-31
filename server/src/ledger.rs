//! The small ledger (docs/decisions.md fallback: accounts, journal
//! entries, lines, reversals, audit log — no Ledgers crates).
//!
//! Rules enforced here AND in the database:
//! - Money is whole centavos (i64 / BIGINT). No floats anywhere.
//! - Every entry balances: debits == credits. The app checks before the
//!   batch; a deferred constraint trigger checks at commit as the
//!   backstop. Unbalanced entries can never exist.
//! - Corrections are reversals. The database forbids UPDATE/DELETE on
//!   `journal_entries` and `journal_lines`.

use sqlx::{PgPool, Row};

use crate::audit::{self, AuditEvent};
use crate::error::AppError;
use crate::state::{new_id, now_rfc3339, today};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
}

impl Side {
    pub fn as_str(self) -> &'static str {
        match self {
            Side::Debit => "debit",
            Side::Credit => "credit",
        }
    }
}

pub struct PostLine {
    pub account_number: String,
    pub side: Side,
    pub amount_centavos: i64,
    pub memo: Option<String>,
}

pub struct PostEntry {
    /// `YYYY-MM-DD`
    pub entry_date: String,
    pub description: String,
    /// One of: manual, expense, billing, payroll, reversal.
    pub source: &'static str,
    pub external_id: Option<String>,
    pub lines: Vec<PostLine>,
    pub created_by: String,
}

const SOURCES: [&str; 5] = ["manual", "expense", "billing", "payroll", "reversal"];

fn validate_entry_date(date: &str) -> Result<(), AppError> {
    let ok = date.len() == 10
        && date.as_bytes()[4] == b'-'
        && date.as_bytes()[7] == b'-'
        && date[..4].bytes().all(|b| b.is_ascii_digit())
        && date[5..7].bytes().all(|b| b.is_ascii_digit())
        && date[8..].bytes().all(|b| b.is_ascii_digit());
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(vec![crate::contract::FieldError {
            field: "entry_date".to_string(),
            message: "must be YYYY-MM-DD".to_string(),
        }]))
    }
}

async fn check_accounts_exist(pool: &PgPool, lines: &[PostLine]) -> Result<(), AppError> {
    for line in lines {
        let row = sqlx::query("SELECT active FROM accounts WHERE number = $1")
            .bind(&line.account_number)
            .fetch_optional(pool)
            .await?;
        match row {
            None => {
                return Err(AppError::Unprocessable(format!(
                    "unknown account number {}",
                    line.account_number
                )));
            }
            Some(row) => {
                let active: bool = row.try_get("active")?;
                if !active {
                    return Err(AppError::Unprocessable(format!(
                        "account {} is archived",
                        line.account_number
                    )));
                }
            }
        }
    }
    Ok(())
}

fn balance_check(lines: &[PostLine]) -> Result<(), AppError> {
    let debits: i64 = lines
        .iter()
        .filter(|l| l.side == Side::Debit)
        .map(|l| l.amount_centavos)
        .sum();
    let credits: i64 = lines
        .iter()
        .filter(|l| l.side == Side::Credit)
        .map(|l| l.amount_centavos)
        .sum();
    if debits != credits {
        return Err(AppError::Unprocessable(format!(
            "journal entry is unbalanced: debits {debits} != credits {credits} centavos"
        )));
    }
    Ok(())
}

/// Post one balanced entry (entry + lines + audit event in one batch).
pub async fn post_entry(pool: &PgPool, p: PostEntry) -> Result<String, AppError> {
    if p.lines.is_empty() {
        return Err(AppError::Validation(vec![crate::contract::FieldError {
            field: "lines".to_string(),
            message: "an entry needs at least two lines".to_string(),
        }]));
    }
    for line in &p.lines {
        if line.amount_centavos <= 0 {
            return Err(AppError::Validation(vec![crate::contract::FieldError {
                field: "lines[].amount_centavos".to_string(),
                message: "line amounts must be positive whole centavos".to_string(),
            }]));
        }
    }
    validate_entry_date(&p.entry_date)?;
    if !SOURCES.contains(&p.source) {
        return Err(AppError::Validation(vec![crate::contract::FieldError {
            field: "source".to_string(),
            message: format!("source must be one of {SOURCES:?}"),
        }]));
    }
    check_accounts_exist(pool, &p.lines).await?;
    balance_check(&p.lines)?;

    let entry_id = new_id();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO journal_entries (id, entry_date, description, source, external_id, reversal_of, created_by, created_at) \
         VALUES ($1, $2, $3, $4, $5, NULL, $6, $7)",
    )
    .bind(&entry_id)
    .bind(&p.entry_date)
    .bind(&p.description)
    .bind(p.source)
    .bind(&p.external_id)
    .bind(&p.created_by)
    .bind(now_rfc3339())
    .execute(&mut *tx)
    .await?;
    for line in &p.lines {
        sqlx::query(
            "INSERT INTO journal_lines (id, entry_id, account_number, side, amount_centavos, memo) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(new_id())
        .bind(&entry_id)
        .bind(&line.account_number)
        .bind(line.side.as_str())
        .bind(line.amount_centavos)
        .bind(&line.memo)
        .execute(&mut *tx)
        .await?;
    }
    audit::append_in_tx(
        &mut tx,
        &AuditEvent::allowed(&p.created_by, "journal.post_entry", vec![entry_id.clone()]),
    )
    .await?;
    tx.commit().await?;
    Ok(entry_id)
}

/// Reverse a posted entry by posting its mirror (never edits or deletes).
pub async fn reverse_entry(
    pool: &PgPool,
    entry_id: &str,
    created_by: &str,
) -> Result<String, AppError> {
    let original: Option<(String, String, Option<String>)> =
        sqlx::query("SELECT description, source, reversal_of FROM journal_entries WHERE id = $1")
            .bind(entry_id)
            .fetch_optional(pool)
            .await?
            .map(|row| -> Result<_, sqlx::Error> {
                Ok((
                    row.try_get("description")?,
                    row.try_get("source")?,
                    row.try_get("reversal_of")?,
                ))
            })
            .transpose()?;
    let (description, _source, reversal_of) = original.ok_or(AppError::NotFound)?;
    if reversal_of.is_some() {
        return Err(AppError::Conflict("cannot reverse a reversal".to_string()));
    }

    let lines: Vec<(String, String, i64, Option<String>)> = sqlx::query(
        "SELECT account_number, side, amount_centavos, memo FROM journal_lines WHERE entry_id = $1 ORDER BY id",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|row| -> Result<_, sqlx::Error> {
        Ok((
            row.try_get("account_number")?,
            row.try_get("side")?,
            row.try_get("amount_centavos")?,
            row.try_get("memo")?,
        ))
    })
    .collect::<Result<_, _>>()?;

    let new_id_value = new_id();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO journal_entries (id, entry_date, description, source, external_id, reversal_of, created_by, created_at) \
         VALUES ($1, $2, $3, 'reversal', NULL, $4, $5, $6)",
    )
    .bind(&new_id_value)
    .bind(today())
    .bind(format!("Reversal of {description}"))
    .bind(entry_id)
    .bind(created_by)
    .bind(now_rfc3339())
    .execute(&mut *tx)
    .await?;
    for (account_number, side, amount_centavos, memo) in &lines {
        let mirrored = match side.as_str() {
            "debit" => Side::Credit,
            _ => Side::Debit,
        };
        sqlx::query(
            "INSERT INTO journal_lines (id, entry_id, account_number, side, amount_centavos, memo) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(new_id())
        .bind(&new_id_value)
        .bind(account_number)
        .bind(mirrored.as_str())
        .bind(amount_centavos)
        .bind(memo)
        .execute(&mut *tx)
        .await?;
    }
    audit::append_in_tx(
        &mut tx,
        &AuditEvent::allowed(
            created_by,
            "journal.reverse",
            vec![entry_id.to_string(), new_id_value.clone()],
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(new_id_value)
}

pub struct TrialBalanceRow {
    pub account_code: String,
    pub debit_centavos: i64,
    pub credit_centavos: i64,
    pub balance_centavos: i64,
}

/// Trial balance for one `YYYY-MM` period (server sums; the model never
/// calculates).
pub async fn trial_balance(pool: &PgPool, period: &str) -> Result<Vec<TrialBalanceRow>, AppError> {
    let ok = period.len() == 7
        && period.as_bytes()[4] == b'-'
        && period[..4].bytes().all(|b| b.is_ascii_digit())
        && period[5..].bytes().all(|b| b.is_ascii_digit());
    if !ok {
        return Err(AppError::Validation(vec![crate::contract::FieldError {
            field: "period".to_string(),
            message: "must be YYYY-MM".to_string(),
        }]));
    }
    let rows = sqlx::query(
        "SELECT jl.account_number AS account, \
                COALESCE(SUM(CASE WHEN jl.side = 'debit' THEN jl.amount_centavos END), 0)::BIGINT AS debits, \
                COALESCE(SUM(CASE WHEN jl.side = 'credit' THEN jl.amount_centavos END), 0)::BIGINT AS credits \
         FROM journal_lines jl \
         JOIN journal_entries je ON je.id = jl.entry_id \
         WHERE substring(je.entry_date, 1, 7) = $1 \
         GROUP BY jl.account_number ORDER BY jl.account_number",
    )
    .bind(period)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| -> Result<TrialBalanceRow, sqlx::Error> {
            let debits: i64 = row.try_get("debits")?;
            let credits: i64 = row.try_get("credits")?;
            Ok(TrialBalanceRow {
                account_code: row.try_get("account")?,
                debit_centavos: debits,
                credit_centavos: credits,
                balance_centavos: debits - credits,
            })
        })
        .collect::<Result<_, _>>()
        .map_err(AppError::Database)
}
