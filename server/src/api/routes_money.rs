//! /payments, /documents (private file storage), /expenses (drafts).

use axum::Json;
use axum::extract::{Multipart, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::Response;
use sqlx::Row;

use crate::audit::{self, AuditEvent};
use crate::auth;
use crate::contract::*;
use crate::error::AppError;
use crate::state::{AppState, new_id, now_rfc3339};

use super::{
    Result, field, from_wire, json_resp, row_i64, row_json, row_opt_str, row_str, row_u64, to_wire,
};

// ── Payments ─────────────────────────────────────────────────────────────────

const PAYMENT_COLS: &str = "id, billing_statement_id, customer_id, amount_centavos, method, \
                            received_at, reference, recorded_by, notes";

async fn load_payment(pool: &sqlx::PgPool, id: &str) -> Result<Payment> {
    let row = sqlx::query(&format!(
        "SELECT {PAYMENT_COLS} FROM payments WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Payment {
        id: row_str(&row, "id")?,
        billing_statement_id: row_opt_str(&row, "billing_statement_id")?,
        customer_id: row_opt_str(&row, "customer_id")?,
        amount_centavos: row_i64(&row, "amount_centavos")?,
        method: from_wire(&row_str(&row, "method")?),
        received_at: row_str(&row, "received_at")?,
        reference: row_opt_str(&row, "reference")?,
        recorded_by: row_str(&row, "recorded_by")?,
        notes: row_opt_str(&row, "notes")?,
    })
}

pub async fn list_payments(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Payment>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {PAYMENT_COLS} FROM payments ORDER BY received_at DESC"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(Payment {
            id: row_str(row, "id")?,
            billing_statement_id: row_opt_str(row, "billing_statement_id")?,
            customer_id: row_opt_str(row, "customer_id")?,
            amount_centavos: row_i64(row, "amount_centavos")?,
            method: from_wire(&row_str(row, "method")?),
            received_at: row_str(row, "received_at")?,
            reference: row_opt_str(row, "reference")?,
            recorded_by: row_str(row, "recorded_by")?,
            notes: row_opt_str(row, "notes")?,
        });
    }
    Ok(Json(out))
}

pub async fn get_payment(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Payment>> {
    auth::load_auth(&st.pool, &headers).await?;
    Ok(Json(load_payment(&st.pool, &id).await?))
}

pub async fn create_payment(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PaymentInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    if body.amount_centavos <= 0 {
        return Err(AppError::Validation(vec![field(
            "amount_centavos",
            "must be positive whole centavos",
        )]));
    }
    let mut total: Option<i64> = None;
    let mut paid_before: i64 = 0;
    if let Some(billing_id) = &body.billing_statement_id {
        let row = sqlx::query(
            "SELECT total_centavos, amount_paid_centavos FROM billing_statements WHERE id = $1",
        )
        .bind(billing_id)
        .fetch_optional(&st.pool)
        .await?
        .ok_or(AppError::NotFound)?;
        total = Some(row_i64(&row, "total_centavos")?);
        paid_before = row_i64(&row, "amount_paid_centavos")?;
    }
    let id = new_id();
    let received_at = body.received_at.clone().unwrap_or_else(now_rfc3339);
    sqlx::query(
        "INSERT INTO payments (id, billing_statement_id, customer_id, amount_centavos, method, \
                received_at, reference, recorded_by, notes) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(&id)
    .bind(body.billing_statement_id.as_deref())
    .bind(body.customer_id.as_deref())
    .bind(body.amount_centavos)
    .bind(to_wire(&body.method))
    .bind(&received_at)
    .bind(body.reference.as_deref())
    .bind(&auth_user.user_id)
    .bind(body.notes.as_deref())
    .execute(&st.pool)
    .await?;
    if let (Some(billing_id), Some(total)) = (&body.billing_statement_id, total) {
        let paid = paid_before + body.amount_centavos;
        let status = if paid >= total {
            "paid"
        } else {
            "partially_paid"
        };
        sqlx::query(
            "UPDATE billing_statements SET amount_paid_centavos = $2, status = $3, \
                    updated_at = $4 \
             WHERE id = $1",
        )
        .bind(billing_id)
        .bind(paid)
        .bind(status)
        .bind(now_rfc3339())
        .execute(&st.pool)
        .await?;
    }
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "payment.create", vec![id.clone()]),
    )
    .await?;
    json_resp(
        StatusCode::CREATED,
        &load_payment(&st.pool, &id).await?,
        vec![],
    )
}

// ── Documents (private files) ────────────────────────────────────────────────

/// Keep only safe characters in stored file names (no path traversal).
fn sanitize_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "upload".to_string()
    } else {
        cleaned
    }
}

fn map_document(row: &sqlx::postgres::PgRow) -> Result<Document> {
    Ok(Document {
        id: row_str(row, "id")?,
        kind: from_wire(&row_str(row, "kind")?),
        ref_id: row_str(row, "ref_id")?,
        file_name: row_str(row, "file_name")?,
        content_type: row_str(row, "content_type")?,
        size_bytes: row_u64(row, "size_bytes")?,
        uploaded_by: row_str(row, "uploaded_by")?,
        created_at: row_str(row, "created_at")?,
    })
}

const DOCUMENT_COLS: &str = "id, kind, ref_id, file_name, content_type, size_bytes, \
                             uploaded_by, created_at";

pub async fn list_documents(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Document>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {DOCUMENT_COLS} FROM documents ORDER BY created_at DESC"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(map_document(row)?);
    }
    Ok(Json(out))
}

pub async fn upload_document(
    State(st): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut file_name = String::new();
    let mut content_type = String::from("application/octet-stream");
    let mut kind = String::new();
    let mut ref_id = String::new();

    while let Some(field) = multipart.next_field().await.map_err(AppError::Upload)? {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "file" => {
                if let Some(n) = field.file_name() {
                    file_name = n.to_string();
                }
                if let Some(ct) = field.content_type() {
                    content_type = ct.to_string();
                }
                file_bytes = Some(field.bytes().await.map_err(AppError::Upload)?.to_vec());
            }
            "kind" => {
                let bytes = field.bytes().await.map_err(AppError::Upload)?;
                kind = String::from_utf8_lossy(&bytes).to_string();
            }
            "ref_id" => {
                let bytes = field.bytes().await.map_err(AppError::Upload)?;
                ref_id = String::from_utf8_lossy(&bytes).to_string();
            }
            _ => {
                let _ = field.bytes().await;
            }
        }
    }

    // kind is quotation | billing_statement only — no invoice kind exists.
    let doc_kind: DocumentKind = match kind.as_str() {
        "quotation" => DocumentKind::Quotation,
        "billing_statement" => DocumentKind::BillingStatement,
        _ => {
            return Err(AppError::Validation(vec![field(
                "kind",
                "must be quotation or billing_statement",
            )]));
        }
    };
    let Some(bytes) = file_bytes else {
        return Err(AppError::Validation(vec![field("file", "is required")]));
    };
    if ref_id.trim().is_empty() {
        return Err(AppError::Validation(vec![field(
            "ref_id",
            "must name the quotation or billing statement",
        )]));
    }
    // The referenced document must exist.
    let table = match doc_kind {
        DocumentKind::Quotation => "quotes",
        DocumentKind::BillingStatement => "billing_statements",
    };
    let exists = sqlx::query(&format!("SELECT id FROM {table} WHERE id = $1"))
        .bind(&ref_id)
        .fetch_optional(&st.pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::Unprocessable(
            "unknown ref_id for this document kind".to_string(),
        ));
    }

    let id = new_id();
    let safe_name = sanitize_file_name(if file_name.is_empty() {
        "upload"
    } else {
        &file_name
    });
    let dir = st.config.data_dir.join("documents").join(&id);
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(&safe_name);
    std::fs::write(&path, &bytes)?;

    sqlx::query(
        "INSERT INTO documents (id, kind, ref_id, file_name, content_type, size_bytes, \
                storage_path, uploaded_by, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(&id)
    .bind(to_wire(&doc_kind))
    .bind(&ref_id)
    .bind(&safe_name)
    .bind(&content_type)
    .bind(bytes.len() as i64)
    .bind(path.to_string_lossy().to_string())
    .bind(&auth_user.user_id)
    .bind(now_rfc3339())
    .execute(&st.pool)
    .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "document.upload", vec![id.clone()]),
    )
    .await?;

    let row = sqlx::query(&format!(
        "SELECT {DOCUMENT_COLS} FROM documents WHERE id = $1"
    ))
    .bind(&id)
    .fetch_one(&st.pool)
    .await?;
    json_resp(StatusCode::CREATED, &map_document(&row)?, vec![])
}

pub async fn download_document(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    auth::load_auth(&st.pool, &headers).await?;
    let row =
        sqlx::query("SELECT file_name, content_type, storage_path FROM documents WHERE id = $1")
            .bind(&id)
            .fetch_optional(&st.pool)
            .await?
            .ok_or(AppError::NotFound)?;
    let file_name: String = row_str(&row, "file_name")?;
    let content_type: String = row_str(&row, "content_type")?;
    let storage_path: String = row_str(&row, "storage_path")?;
    let bytes = std::fs::read(&storage_path)?;
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{file_name}\""),
        )
        .body(axum::body::Body::from(bytes))?)
}

// ── Expenses (drafts) ────────────────────────────────────────────────────────

const EXPENSE_COLS: &str = "id, vendor_name, description, amount_centavos, category, \
                            expense_date, receipt_document_ids, status, created_by, created_at, \
                            updated_at, submitted_at, decided_by, decided_at, decision_reason";

async fn load_expense(pool: &sqlx::PgPool, id: &str) -> Result<ExpenseDraft> {
    let row = sqlx::query(&format!(
        "SELECT {EXPENSE_COLS} FROM expense_drafts WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(ExpenseDraft {
        id: row_str(&row, "id")?,
        vendor_name: row_opt_str(&row, "vendor_name")?,
        description: row_str(&row, "description")?,
        amount_centavos: row_opt_i64_public(&row, "amount_centavos")?,
        category: row_opt_str(&row, "category")?,
        expense_date: row_opt_str(&row, "expense_date")?,
        receipt_document_ids: row_json(&row, "receipt_document_ids")?,
        status: from_wire(&row_str(&row, "status")?),
        created_by: row_str(&row, "created_by")?,
        created_at: row_str(&row, "created_at")?,
        updated_at: row_str(&row, "updated_at")?,
        submitted_at: row_opt_str(&row, "submitted_at")?,
        decided_by: row_opt_str(&row, "decided_by")?,
        decided_at: row_opt_str(&row, "decided_at")?,
        decision_reason: row_opt_str(&row, "decision_reason")?,
    })
}

/// amount_centavos is nullable in the DB; this maps NULL → None.
fn row_opt_i64_public(row: &sqlx::postgres::PgRow, col: &str) -> Result<Option<i64>> {
    row.try_get::<Option<i64>, _>(col)
        .map_err(AppError::Database)
}

pub async fn list_expenses(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<ExpenseDraft>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {EXPENSE_COLS} FROM expense_drafts ORDER BY created_at DESC"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(load_expense_row(row)?);
    }
    Ok(Json(out))
}

fn load_expense_row(row: &sqlx::postgres::PgRow) -> Result<ExpenseDraft> {
    Ok(ExpenseDraft {
        id: row_str(row, "id")?,
        vendor_name: row_opt_str(row, "vendor_name")?,
        description: row_str(row, "description")?,
        amount_centavos: row_opt_i64_public(row, "amount_centavos")?,
        category: row_opt_str(row, "category")?,
        expense_date: row_opt_str(row, "expense_date")?,
        receipt_document_ids: row_json(row, "receipt_document_ids")?,
        status: from_wire(&row_str(row, "status")?),
        created_by: row_str(row, "created_by")?,
        created_at: row_str(row, "created_at")?,
        updated_at: row_str(row, "updated_at")?,
        submitted_at: row_opt_str(row, "submitted_at")?,
        decided_by: row_opt_str(row, "decided_by")?,
        decided_at: row_opt_str(row, "decided_at")?,
        decision_reason: row_opt_str(row, "decision_reason")?,
    })
}

pub async fn get_expense(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ExpenseDraft>> {
    auth::load_auth(&st.pool, &headers).await?;
    Ok(Json(load_expense(&st.pool, &id).await?))
}

pub async fn create_expense(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ExpenseDraftInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    if body.description.trim().is_empty() {
        return Err(AppError::Validation(vec![field(
            "description",
            "must not be empty",
        )]));
    }
    if let Some(amount) = body.amount_centavos
        && amount <= 0
    {
        return Err(AppError::Validation(vec![field(
            "amount_centavos",
            "must be positive whole centavos",
        )]));
    }
    // Receipt documents must exist (untrusted ids are data, never trusted).
    for doc_id in &body.receipt_document_ids {
        let row = sqlx::query("SELECT id FROM documents WHERE id = $1")
            .bind(doc_id)
            .fetch_optional(&st.pool)
            .await?;
        if row.is_none() {
            return Err(AppError::Unprocessable(format!(
                "unknown receipt document {doc_id}"
            )));
        }
    }
    let id = new_id();
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO expense_drafts (id, vendor_name, description, amount_centavos, category, \
                expense_date, receipt_document_ids, status, created_by, created_at, updated_at, \
                submitted_at, decided_by, decided_at, decision_reason) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'draft', $8, $9, $9, NULL, NULL, NULL, NULL)",
    )
    .bind(&id)
    .bind(body.vendor_name.as_deref())
    .bind(&body.description)
    .bind(body.amount_centavos)
    .bind(body.category.as_deref())
    .bind(body.expense_date.as_deref())
    .bind(serde_json::to_value(&body.receipt_document_ids)?)
    .bind(&auth_user.user_id)
    .bind(&now)
    .execute(&st.pool)
    .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "expense.create", vec![id.clone()]),
    )
    .await?;
    json_resp(
        StatusCode::CREATED,
        &load_expense(&st.pool, &id).await?,
        vec![],
    )
}

pub async fn update_expense(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<ExpenseDraftInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let existing = load_expense(&st.pool, &id).await?;
    if existing.status != ExpenseStatus::Draft {
        return Err(AppError::Conflict(
            "only draft expenses can be edited".to_string(),
        ));
    }
    if body.description.trim().is_empty() {
        return Err(AppError::Validation(vec![field(
            "description",
            "must not be empty",
        )]));
    }
    for doc_id in &body.receipt_document_ids {
        let row = sqlx::query("SELECT id FROM documents WHERE id = $1")
            .bind(doc_id)
            .fetch_optional(&st.pool)
            .await?;
        if row.is_none() {
            return Err(AppError::Unprocessable(format!(
                "unknown receipt document {doc_id}"
            )));
        }
    }
    let result = sqlx::query(
        "UPDATE expense_drafts SET vendor_name = $2, description = $3, amount_centavos = $4, \
                category = $5, expense_date = $6, receipt_document_ids = $7, updated_at = $8 \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(body.vendor_name.as_deref())
    .bind(&body.description)
    .bind(body.amount_centavos)
    .bind(body.category.as_deref())
    .bind(body.expense_date.as_deref())
    .bind(serde_json::to_value(&body.receipt_document_ids)?)
    .bind(now_rfc3339())
    .execute(&st.pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "expense.update", vec![id.clone()]),
    )
    .await?;
    json_resp(StatusCode::OK, &load_expense(&st.pool, &id).await?, vec![])
}

/// Submit a draft for owner approval (raises an approval of kind
/// `posting`; the draft becomes a posting only through the owner).
pub async fn submit_expense(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let existing = load_expense(&st.pool, &id).await?;
    if existing.status != ExpenseStatus::Draft {
        return Err(AppError::Conflict(
            "only draft expenses can be submitted".to_string(),
        ));
    }
    let pending: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM approvals WHERE target_kind = 'posting' AND target_id = $1 \
                AND status = 'pending'",
    )
    .bind(&id)
    .fetch_optional(&st.pool)
    .await?;
    if pending.is_some() {
        return Err(AppError::Conflict(
            "already waiting for owner approval".to_string(),
        ));
    }
    super::routes_ops::insert_approval(&st.pool, &auth_user.user_id, "posting", &id).await?;
    sqlx::query(
        "UPDATE expense_drafts SET status = 'pending_approval', submitted_at = $2, \
                updated_at = $2 \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(now_rfc3339())
    .execute(&st.pool)
    .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "expense.submit", vec![id.clone()]),
    )
    .await?;
    json_resp(StatusCode::OK, &load_expense(&st.pool, &id).await?, vec![])
}

/// Re-exported for routes_ops when approving an expense posting.
pub(crate) async fn expense_amount_and_date(
    pool: &sqlx::PgPool,
    expense_id: &str,
) -> Result<(Option<i64>, Option<String>, String)> {
    let row = sqlx::query(
        "SELECT amount_centavos, expense_date, description FROM expense_drafts WHERE id = $1",
    )
    .bind(expense_id)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok((
        row.try_get::<Option<i64>, _>("amount_centavos")
            .map_err(AppError::Database)?,
        row.try_get::<Option<String>, _>("expense_date")
            .map_err(AppError::Database)?,
        row_str(&row, "description")?,
    ))
}
