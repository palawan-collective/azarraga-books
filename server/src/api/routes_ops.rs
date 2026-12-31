//! /approvals, /deadlines, /payroll-runs, /forms, /ledger/reports,
//! /home, /chat.
//!
//! Approvals are owner-only (the server enforces it, not the screen).
//! Payroll and forms answer `rule_unconfirmed` until the accountant
//! confirms the rules — the model never calculates them and nothing is
//! invented.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use sqlx::Row;

use crate::audit::{self, AuditEvent};
use crate::auth;
use crate::contract::*;
use crate::error::AppError;
use crate::ledger::{self, PostEntry, PostLine, Side};
use crate::state::{AppState, current_month, new_id, now_rfc3339, today};

use super::{Result, from_wire, row_opt_str, row_str};

// ── Approvals ────────────────────────────────────────────────────────────────

/// Raises a pending approval. Used by billing submit and expense submit.
pub(super) async fn insert_approval(
    pool: &sqlx::PgPool,
    requested_by: &str,
    target_kind: &str,
    target_id: &str,
) -> Result<String> {
    let id = new_id();
    sqlx::query(
        "INSERT INTO approvals (id, target_kind, target_id, status, requested_by, requested_at, \
                decided_by, decided_at, decision_reason) \
         VALUES ($1, $2, $3, 'pending', $4, $5, NULL, NULL, NULL)",
    )
    .bind(&id)
    .bind(target_kind)
    .bind(target_id)
    .bind(requested_by)
    .bind(now_rfc3339())
    .execute(pool)
    .await?;
    Ok(id)
}

#[derive(serde::Deserialize)]
pub struct ApprovalQuery {
    pub status: Option<String>,
}

const APPROVAL_COLS: &str = "id, target_kind, target_id, status, requested_by, requested_at, \
                             decided_by, decided_at, decision_reason";

fn map_approval(row: &sqlx::postgres::PgRow) -> Result<Approval> {
    Ok(Approval {
        id: row_str(row, "id")?,
        target: ApprovalTarget {
            kind: from_wire(&row_str(row, "target_kind")?),
            id: row_str(row, "target_id")?,
        },
        status: from_wire(&row_str(row, "status")?),
        requested_by: row_str(row, "requested_by")?,
        requested_at: row_str(row, "requested_at")?,
        decided_by: row_opt_str(row, "decided_by")?,
        decided_at: row_opt_str(row, "decided_at")?,
        decision_reason: row_opt_str(row, "decision_reason")?,
    })
}

pub async fn list_approvals(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ApprovalQuery>,
) -> Result<Json<Vec<Approval>>> {
    let auth_user = auth::load_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    let status = query
        .status
        .clone()
        .unwrap_or_else(|| "pending".to_string());
    if !matches!(status.as_str(), "pending" | "approved" | "rejected") {
        return Err(AppError::Validation(vec![super::field(
            "status",
            "must be pending, approved or rejected",
        )]));
    }
    let rows = sqlx::query(&format!(
        "SELECT {APPROVAL_COLS} FROM approvals WHERE status = $1 ORDER BY requested_at DESC"
    ))
    .bind(&status)
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(map_approval(row)?);
    }
    Ok(Json(out))
}

fn is_iso_date(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value[..4].bytes().all(|b| b.is_ascii_digit())
        && value[5..7].bytes().all(|b| b.is_ascii_digit())
        && value[8..].bytes().all(|b| b.is_ascii_digit())
}

pub async fn decide_approval(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<ApprovalDecisionInput>,
) -> Result<Json<Approval>> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    // Owner-only: staff are refused here, whatever the screen shows.
    auth::require_owner(&auth_user)?;

    let row = sqlx::query(&format!(
        "SELECT {APPROVAL_COLS} FROM approvals WHERE id = $1"
    ))
    .bind(&id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    let approval = map_approval(&row)?;
    if approval.status != ApprovalStatus::Pending {
        return Err(AppError::Conflict("already decided".to_string()));
    }
    let decided = body.decision == ApprovalDecision::Approved;
    let now = now_rfc3339();

    sqlx::query(
        "UPDATE approvals SET status = $2, decided_by = $3, decided_at = $4, \
                decision_reason = $5 \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(to_wire_public(&body.decision))
    .bind(&auth_user.user_id)
    .bind(&now)
    .bind(body.reason.as_deref())
    .execute(&st.pool)
    .await?;

    match (decided, approval.target.kind) {
        (true, ApprovalTargetKind::BillingStatement) => {
            let result = sqlx::query(
                "UPDATE billing_statements SET status = 'approved', approved_by = $2, \
                        approved_at = $3, updated_at = $3 \
                 WHERE id = $1 AND status = 'draft'",
            )
            .bind(&approval.target.id)
            .bind(&auth_user.user_id)
            .bind(&now)
            .execute(&st.pool)
            .await?;
            if result.rows_affected() == 0 {
                return Err(AppError::Conflict(
                    "billing statement is not in draft".to_string(),
                ));
            }
        }
        (true, ApprovalTargetKind::Posting) => {
            let (amount, expense_date, description) =
                super::routes_money::expense_amount_and_date(&st.pool, &approval.target.id).await?;
            let result = sqlx::query(
                "UPDATE expense_drafts SET status = 'approved', decided_by = $2, \
                        decided_at = $3, updated_at = $3 \
                 WHERE id = $1 AND status = 'pending_approval'",
            )
            .bind(&approval.target.id)
            .bind(&auth_user.user_id)
            .bind(&now)
            .execute(&st.pool)
            .await?;
            if result.rows_affected() == 0 {
                return Err(AppError::Conflict(
                    "expense is not pending approval".to_string(),
                ));
            }
            // The draft becomes a posting only through this owner approval.
            if let Some(amount) = amount.filter(|a| *a > 0) {
                let entry_date = expense_date
                    .filter(|d| is_iso_date(d))
                    .unwrap_or_else(today);
                ledger::post_entry(
                    &st.pool,
                    PostEntry {
                        entry_date,
                        description: format!("Expense: {description}"),
                        source: "expense",
                        external_id: Some(approval.target.id.clone()),
                        lines: vec![
                            PostLine {
                                account_number: "5010".to_string(),
                                side: Side::Debit,
                                amount_centavos: amount,
                                memo: None,
                            },
                            PostLine {
                                account_number: "1010".to_string(),
                                side: Side::Credit,
                                amount_centavos: amount,
                                memo: None,
                            },
                        ],
                        created_by: auth_user.user_id.clone(),
                    },
                )
                .await?;
            }
        }
        (true, ApprovalTargetKind::PayrollRun) => {
            sqlx::query(
                "UPDATE payroll_runs SET status = 'approved', approved_by = $2, \
                        approved_at = $3 \
                 WHERE id = $1 AND status = 'pending_approval'",
            )
            .bind(&approval.target.id)
            .bind(&auth_user.user_id)
            .bind(&now)
            .execute(&st.pool)
            .await?;
        }
        // Tax forms are never posted by the app: a person files and pays.
        (true, ApprovalTargetKind::TaxForm) => {}
        (false, ApprovalTargetKind::Posting) => {
            sqlx::query(
                "UPDATE expense_drafts SET status = 'rejected', decided_by = $2, \
                        decided_at = $3, decision_reason = $4, updated_at = $3 \
                 WHERE id = $1 AND status = 'pending_approval'",
            )
            .bind(&approval.target.id)
            .bind(&auth_user.user_id)
            .bind(&now)
            .bind(body.reason.as_deref())
            .execute(&st.pool)
            .await?;
        }
        (false, ApprovalTargetKind::PayrollRun) => {
            sqlx::query(
                "UPDATE payroll_runs SET status = 'rejected' WHERE id = $1 \
                        AND status = 'pending_approval'",
            )
            .bind(&approval.target.id)
            .execute(&st.pool)
            .await?;
        }
        // Billing statements and tax forms stay as they are on rejection.
        (false, _) => {}
    }

    audit::append(
        &st.pool,
        &AuditEvent::allowed(
            &auth_user.user_id,
            "approval.decision",
            vec![id.clone(), approval.target.id.clone()],
        ),
    )
    .await?;

    let row = sqlx::query(&format!(
        "SELECT {APPROVAL_COLS} FROM approvals WHERE id = $1"
    ))
    .bind(&id)
    .fetch_one(&st.pool)
    .await?;
    Ok(Json(map_approval(&row)?))
}

fn to_wire_public<T: serde::Serialize>(value: &T) -> String {
    super::to_wire(value)
}

// ── Deadlines ────────────────────────────────────────────────────────────────

#[derive(serde::Deserialize)]
pub struct DeadlineQuery {
    pub from: Option<String>,
    pub to: Option<String>,
}

const DEADLINE_COLS: &str = "id, code, title, description, due_date, period, status, \
                             source_reference, confirmed_by, confirmed_at";

fn map_deadline(row: &sqlx::postgres::PgRow) -> Result<Deadline> {
    Ok(Deadline {
        id: row_str(row, "id")?,
        code: row_str(row, "code")?,
        title: row_str(row, "title")?,
        description: row_opt_str(row, "description")?,
        due_date: row_str(row, "due_date")?,
        period: row_opt_str(row, "period")?,
        status: from_wire(&row_str(row, "status")?),
        source_reference: row_opt_str(row, "source_reference")?,
        confirmed_by: row_opt_str(row, "confirmed_by")?,
        confirmed_at: row_opt_str(row, "confirmed_at")?,
    })
}

pub async fn list_deadlines(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DeadlineQuery>,
) -> Result<Json<Vec<Deadline>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {DEADLINE_COLS} FROM deadlines \
         WHERE ($2::text IS NULL OR due_date >= $2) AND ($3::text IS NULL OR due_date <= $3) \
         ORDER BY due_date"
    ))
    .bind(query.from.as_deref())
    .bind(query.to.as_deref())
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(map_deadline(row)?);
    }
    Ok(Json(out))
}

pub async fn get_deadline(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Deadline>> {
    auth::load_auth(&st.pool, &headers).await?;
    let row = sqlx::query(&format!(
        "SELECT {DEADLINE_COLS} FROM deadlines WHERE id = $1"
    ))
    .bind(&id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Json(map_deadline(&row)?))
}

// ── Payroll runs ─────────────────────────────────────────────────────────────

const PAYROLL_COLS: &str = "id, period_label, pay_frequency, status, employee_count, \
                            gross_centavos, deductions_centavos, net_centavos, notes, \
                            created_by, created_at, approved_by, approved_at";

fn map_payroll(row: &sqlx::postgres::PgRow) -> Result<PayrollRun> {
    Ok(PayrollRun {
        id: row_str(row, "id")?,
        period_label: row_str(row, "period_label")?,
        pay_frequency: from_wire(&row_str(row, "pay_frequency")?),
        status: from_wire(&row_str(row, "status")?),
        employee_count: super::row_u32(row, "employee_count")?,
        gross_centavos: super::row_i64(row, "gross_centavos")?,
        deductions_centavos: super::row_i64(row, "deductions_centavos")?,
        net_centavos: super::row_i64(row, "net_centavos")?,
        notes: row_opt_str(row, "notes")?,
        created_by: row_str(row, "created_by")?,
        created_at: row_str(row, "created_at")?,
        approved_by: row_opt_str(row, "approved_by")?,
        approved_at: row_opt_str(row, "approved_at")?,
    })
}

pub async fn list_payroll(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<PayrollRun>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {PAYROLL_COLS} FROM payroll_runs ORDER BY created_at DESC"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(map_payroll(row)?);
    }
    Ok(Json(out))
}

pub async fn get_payroll(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<PayrollRun>> {
    auth::load_auth(&st.pool, &headers).await?;
    let row = sqlx::query(&format!(
        "SELECT {PAYROLL_COLS} FROM payroll_runs WHERE id = $1"
    ))
    .bind(&id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Json(map_payroll(&row)?))
}

/// Payroll is never computed here until the accountant confirms the
/// rates: the rules gate answers `rule_unconfirmed`. The model never
/// calculates payroll — code does, from confirmed `rules/` data only.
pub async fn create_payroll(
    State(_st): State<AppState>,
    headers: HeaderMap,
    Json(_body): Json<PayrollRunInput>,
) -> Result<Json<PayrollRun>> {
    let auth_user = auth::require_mutating_auth(&_st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    Err(AppError::RuleUnconfirmed(
        "payroll rules are not confirmed by the accountant yet; see rules/".to_string(),
    ))
}

// ── Forms ────────────────────────────────────────────────────────────────────

/// Form applicability and values come from confirmed `rules/` entries.
/// Until the accountant confirms them there is nothing applicable to
/// show — an empty list, never invented forms.
pub async fn list_forms(
    State(_st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<FormSummary>>> {
    auth::load_auth(&_st.pool, &headers).await?;
    Ok(Json(vec![]))
}

#[derive(serde::Deserialize)]
pub struct PreviewQuery {
    pub period: String,
}

pub async fn preview_form(
    State(_st): State<AppState>,
    headers: HeaderMap,
    Path(_code): Path<String>,
    Query(_query): Query<PreviewQuery>,
) -> Result<Json<FormPreview>> {
    auth::load_auth(&_st.pool, &headers).await?;
    Err(AppError::RuleUnconfirmed(
        "form rules are not confirmed by the accountant yet; values withheld".to_string(),
    ))
}

// ── Ledger reports ───────────────────────────────────────────────────────────

#[derive(serde::Deserialize)]
pub struct PeriodQuery {
    pub period: String,
}

pub async fn trial_balance(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PeriodQuery>,
) -> Result<Json<TrialBalanceReport>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = ledger::trial_balance(&st.pool, &query.period).await?;
    Ok(Json(TrialBalanceReport {
        period: query.period,
        rows: rows
            .into_iter()
            .map(|row| TrialBalanceRow {
                account_code: row.account_code,
                debit_centavos: row.debit_centavos,
                credit_centavos: row.credit_centavos,
                balance_centavos: row.balance_centavos,
            })
            .collect(),
    }))
}

// ── Home ─────────────────────────────────────────────────────────────────────

async fn approval_label(pool: &sqlx::PgPool, kind: &str, id: &str) -> String {
    let query = match kind {
        "billing_statement" => "SELECT number FROM billing_statements WHERE id = $1",
        "posting" => "SELECT description FROM expense_drafts WHERE id = $1",
        "payroll_run" => "SELECT period_label FROM payroll_runs WHERE id = $1",
        _ => return id.to_string(),
    };
    sqlx::query(query)
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get::<String, _>(0).ok())
        .unwrap_or_else(|| id.to_string())
}

pub async fn home(State(st): State<AppState>, headers: HeaderMap) -> Result<Json<HomeResponse>> {
    let auth_user = auth::load_auth(&st.pool, &headers).await?;
    let month = current_month();

    // Next three deadlines, each marked confirmed/unconfirmed.
    let rows = sqlx::query(&format!(
        "SELECT {DEADLINE_COLS} FROM deadlines ORDER BY due_date LIMIT 3"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut next_deadlines = Vec::new();
    for row in &rows {
        next_deadlines.push(map_deadline(row)?);
    }

    // Documents ready to download (latest five).
    let rows = sqlx::query(
        "SELECT id, kind, ref_id, file_name, created_at FROM documents \
         ORDER BY created_at DESC LIMIT 5",
    )
    .fetch_all(&st.pool)
    .await?;
    let mut ready_documents = Vec::new();
    for row in &rows {
        ready_documents.push(DocumentSummary {
            id: row_str(row, "id")?,
            kind: from_wire(&row_str(row, "kind")?),
            ref_id: row_str(row, "ref_id")?,
            file_name: row_str(row, "file_name")?,
            created_at: row_str(row, "created_at")?,
        });
    }

    // Items waiting for approval — owner only; staff always get an empty list.
    let mut pending_approvals = Vec::new();
    if auth_user.role == Role::Owner {
        let rows = sqlx::query(&format!(
            "SELECT {APPROVAL_COLS} FROM approvals WHERE status = 'pending' \
             ORDER BY requested_at"
        ))
        .fetch_all(&st.pool)
        .await?;
        for row in &rows {
            let kind = row_str(row, "target_kind")?;
            let target_id = row_str(row, "target_id")?;
            pending_approvals.push(ApprovalSummary {
                id: row_str(row, "id")?,
                target_kind: from_wire(&kind),
                target_label: approval_label(&st.pool, &kind, &target_id).await,
                target_id,
                requested_by: row_str(row, "requested_by")?,
                requested_at: row_str(row, "requested_at")?,
            });
        }
    }

    // Monthly totals, computed in code from posted data (centavos).
    let sales: (i64,) = sqlx::query_as::<_, (i64,)>(
        "SELECT COALESCE(SUM(jl.amount_centavos), 0)::BIGINT \
         FROM journal_lines jl JOIN journal_entries je ON je.id = jl.entry_id \
         WHERE jl.account_number = '4010' AND jl.side = 'credit' \
                AND substring(je.entry_date, 1, 7) = $1",
    )
    .bind(&month)
    .fetch_one(&st.pool)
    .await?;
    let expenses: (i64,) = sqlx::query_as::<_, (i64,)>(
        "SELECT COALESCE(SUM(jl.amount_centavos), 0)::BIGINT \
         FROM journal_lines jl JOIN journal_entries je ON je.id = jl.entry_id \
         WHERE jl.account_number = '5010' AND jl.side = 'debit' \
                AND substring(je.entry_date, 1, 7) = $1",
    )
    .bind(&month)
    .fetch_one(&st.pool)
    .await?;
    let unpaid: (i64,) = sqlx::query_as::<_, (i64,)>(
        "SELECT COALESCE(SUM(total_centavos - amount_paid_centavos), 0)::BIGINT \
         FROM billing_statements WHERE status IN ('sent', 'partially_paid')",
    )
    .fetch_one(&st.pool)
    .await?;

    Ok(Json(HomeResponse {
        next_deadlines,
        ready_documents,
        pending_approvals,
        month: MonthlySummary {
            month,
            sales_centavos: sales.0,
            expenses_centavos: expenses.0,
            unpaid_centavos: unpaid.0,
            // Tax reflects what is actually posted to the ledger. With no
            // confirmed tax rules there is nothing posted — 0, not a guess.
            taxes_centavos: 0,
        },
    }))
}

// ── Chat (milestone 5) ───────────────────────────────────────────────────────

pub async fn chat_stub() -> Result<()> {
    Err(AppError::NotImplemented(
        "/chat is not implemented in milestone 1b (the chat agent is milestone 5)".to_string(),
    ))
}
