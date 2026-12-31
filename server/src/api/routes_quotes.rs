//! /quotes and /billing.
//!
//! Naming rule (plan + owner decision): documents are quotation and
//! billing statement — never "official invoice". Totals are
//! server-computed in whole centavos; `tax_centavos` stays 0 until tax
//! rates are confirmed in `rules/` (rules gate — nothing invented).
//! Billing statements become official only through owner approval.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;

use crate::audit::{self, AuditEvent};
use crate::auth;
use crate::contract::*;
use crate::error::AppError;
use crate::state::{AppState, current_year, new_id, now_rfc3339};

use super::{Result, field, from_wire, json_resp, row_i64, row_opt_str, row_str, row_u32, to_wire};

// ── Shared line handling ─────────────────────────────────────────────────────

struct LineSpec {
    product_id: Option<String>,
    product_name: String,
    width_mm: i64,
    height_mm: i64,
    quantity: u32,
    glass_thickness: GlassThickness,
    glass_type: GlassType,
    finish: Finish,
    unit_price_centavos: i64,
    line_total_centavos: i64,
    design_image_url: Option<String>,
    notes: Option<String>,
}

fn validate_line_dims(width_mm: i64, height_mm: i64, quantity: u32) -> Result<()> {
    if width_mm <= 0 || height_mm <= 0 {
        return Err(AppError::Validation(vec![
            field("lines[].width_mm", "must be positive millimetres"),
            field("lines[].height_mm", "must be positive millimetres"),
        ]));
    }
    if quantity == 0 {
        return Err(AppError::Validation(vec![field(
            "lines[].quantity",
            "must be positive",
        )]));
    }
    Ok(())
}

async fn resolve_product_name(
    pool: &sqlx::PgPool,
    input_product_id: &Option<String>,
    input_name: &Option<String>,
) -> Result<String> {
    if let Some(name) = input_name {
        return Ok(name.clone());
    }
    if let Some(pid) = input_product_id {
        let row = sqlx::query("SELECT name FROM products WHERE id = $1")
            .bind(pid)
            .fetch_optional(pool)
            .await?;
        if let Some(row) = row {
            return row_str(&row, "name");
        }
        return Err(AppError::Unprocessable(format!("unknown product {pid}")));
    }
    Ok("Item".to_string())
}

async fn insert_lines(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    table: &str,
    parent_col: &str,
    parent_id: &str,
    lines: &[LineSpec],
) -> Result<()> {
    for line in lines {
        sqlx::query(&format!(
            "INSERT INTO {table} (id, {parent_col}, product_id, product_name, width_mm, \
                    height_mm, quantity, glass_thickness, glass_type, finish, \
                    unit_price_centavos, line_total_centavos, design_image_url, notes) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)"
        ))
        .bind(new_id())
        .bind(parent_id)
        .bind(&line.product_id)
        .bind(&line.product_name)
        .bind(line.width_mm)
        .bind(line.height_mm)
        .bind(line.quantity as i32)
        .bind(to_wire(&line.glass_thickness))
        .bind(to_wire(&line.glass_type))
        .bind(to_wire(&line.finish))
        .bind(line.unit_price_centavos)
        .bind(line.line_total_centavos)
        .bind(line.design_image_url.as_deref())
        .bind(line.notes.as_deref())
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn load_quote_lines(pool: &sqlx::PgPool, quote_id: &str) -> Result<Vec<QuoteLine>> {
    let rows = sqlx::query(
        "SELECT product_id, product_name, width_mm, height_mm, quantity, glass_thickness, \
                glass_type, finish, unit_price_centavos, line_total_centavos, \
                design_image_url, notes \
         FROM quote_lines WHERE quote_id = $1 ORDER BY id",
    )
    .bind(quote_id)
    .fetch_all(pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(QuoteLine {
            product_id: row_opt_str(row, "product_id")?,
            product_name: row_str(row, "product_name")?,
            width_mm: row_i64(row, "width_mm")?,
            height_mm: row_i64(row, "height_mm")?,
            quantity: row_u32(row, "quantity")?,
            glass_thickness: from_wire(&row_str(row, "glass_thickness")?),
            glass_type: from_wire(&row_str(row, "glass_type")?),
            finish: from_wire(&row_str(row, "finish")?),
            unit_price_centavos: row_i64(row, "unit_price_centavos")?,
            line_total_centavos: row_i64(row, "line_total_centavos")?,
            design_image_url: row_opt_str(row, "design_image_url")?,
            notes: row_opt_str(row, "notes")?,
        });
    }
    Ok(out)
}

async fn load_billing_lines(pool: &sqlx::PgPool, billing_id: &str) -> Result<Vec<BillingLine>> {
    let rows = sqlx::query(
        "SELECT product_id, product_name, width_mm, height_mm, quantity, glass_thickness, \
                glass_type, finish, unit_price_centavos, line_total_centavos, \
                design_image_url, notes \
         FROM billing_lines WHERE billing_id = $1 ORDER BY id",
    )
    .bind(billing_id)
    .fetch_all(pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(BillingLine {
            product_id: row_opt_str(row, "product_id")?,
            product_name: row_str(row, "product_name")?,
            width_mm: row_i64(row, "width_mm")?,
            height_mm: row_i64(row, "height_mm")?,
            quantity: row_u32(row, "quantity")?,
            glass_thickness: from_wire(&row_str(row, "glass_thickness")?),
            glass_type: from_wire(&row_str(row, "glass_type")?),
            finish: from_wire(&row_str(row, "finish")?),
            unit_price_centavos: row_i64(row, "unit_price_centavos")?,
            line_total_centavos: row_i64(row, "line_total_centavos")?,
            design_image_url: row_opt_str(row, "design_image_url")?,
            notes: row_opt_str(row, "notes")?,
        });
    }
    Ok(out)
}

pub(super) async fn next_number(pool: &sqlx::PgPool, table: &str, prefix: &str) -> Result<String> {
    let year = current_year();
    let pattern = format!("{prefix}-{year}-%");
    let (count,): (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM {table} WHERE number LIKE $1"
    ))
    .bind(&pattern)
    .fetch_one(pool)
    .await?;
    Ok(format!("{prefix}-{year}-{:04}", count + 1))
}

pub(super) async fn customer_exists(pool: &sqlx::PgPool, customer_id: &str) -> Result<()> {
    let row = sqlx::query("SELECT id FROM customers WHERE id = $1")
        .bind(customer_id)
        .fetch_optional(pool)
        .await?;
    if row.is_none() {
        return Err(AppError::Unprocessable("unknown customer_id".to_string()));
    }
    Ok(())
}

// ── Quotes ───────────────────────────────────────────────────────────────────

const QUOTE_COLS: &str = "id, number, customer_id, status, subtotal_centavos, tax_centavos, \
                          total_centavos, notes, valid_until, created_by, created_at, \
                          updated_at, sent_at";

async fn load_quote(pool: &sqlx::PgPool, id: &str) -> Result<Quote> {
    let row = sqlx::query(&format!("SELECT {QUOTE_COLS} FROM quotes WHERE id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Quote {
        id: row_str(&row, "id")?,
        number: row_str(&row, "number")?,
        customer_id: row_str(&row, "customer_id")?,
        status: from_wire(&row_str(&row, "status")?),
        lines: load_quote_lines(pool, id).await?,
        subtotal_centavos: row_i64(&row, "subtotal_centavos")?,
        tax_centavos: row_i64(&row, "tax_centavos")?,
        total_centavos: row_i64(&row, "total_centavos")?,
        notes: row_opt_str(&row, "notes")?,
        valid_until: row_opt_str(&row, "valid_until")?,
        created_by: row_str(&row, "created_by")?,
        created_at: row_str(&row, "created_at")?,
        updated_at: row_str(&row, "updated_at")?,
        sent_at: row_opt_str(&row, "sent_at")?,
    })
}

pub async fn list_quotes(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Quote>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {QUOTE_COLS} FROM quotes ORDER BY created_at DESC"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        let id = row_str(row, "id")?;
        out.push(Quote {
            id: id.clone(),
            number: row_str(row, "number")?,
            customer_id: row_str(row, "customer_id")?,
            status: from_wire(&row_str(row, "status")?),
            lines: load_quote_lines(&st.pool, &id).await?,
            subtotal_centavos: row_i64(row, "subtotal_centavos")?,
            tax_centavos: row_i64(row, "tax_centavos")?,
            total_centavos: row_i64(row, "total_centavos")?,
            notes: row_opt_str(row, "notes")?,
            valid_until: row_opt_str(row, "valid_until")?,
            created_by: row_str(row, "created_by")?,
            created_at: row_str(row, "created_at")?,
            updated_at: row_str(row, "updated_at")?,
            sent_at: row_opt_str(row, "sent_at")?,
        });
    }
    Ok(Json(out))
}

pub async fn get_quote(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Quote>> {
    auth::load_auth(&st.pool, &headers).await?;
    Ok(Json(load_quote(&st.pool, &id).await?))
}

pub async fn create_quote(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<QuoteInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    customer_exists(&st.pool, &body.customer_id).await?;
    if body.lines.is_empty() {
        return Err(AppError::Validation(vec![field(
            "lines",
            "a quotation needs at least one line",
        )]));
    }
    // Resolve product names before the transaction.
    let mut specs = Vec::new();
    for input in &body.lines {
        validate_line_dims(input.width_mm, input.height_mm, input.quantity)?;
        if input.unit_price_centavos < 0 {
            return Err(AppError::Validation(vec![field(
                "lines[].unit_price_centavos",
                "must not be negative",
            )]));
        }
        let product_name =
            resolve_product_name(&st.pool, &input.product_id, &input.product_name).await?;
        specs.push(LineSpec {
            product_id: input.product_id.clone(),
            product_name,
            width_mm: input.width_mm,
            height_mm: input.height_mm,
            quantity: input.quantity,
            glass_thickness: input.glass_thickness.clone(),
            glass_type: input.glass_type.clone(),
            finish: input.finish.clone(),
            unit_price_centavos: input.unit_price_centavos,
            line_total_centavos: input
                .unit_price_centavos
                .checked_mul(input.quantity as i64)
                .ok_or_else(|| {
                    AppError::Unprocessable("line total overflows centavos".to_string())
                })?,
            design_image_url: input.design_image_url.clone(),
            notes: input.notes.clone(),
        });
    }
    let subtotal: i64 = specs.iter().map(|s| s.line_total_centavos).sum();
    // Tax stays 0 until rates are confirmed in rules/ (rules gate).
    let tax: i64 = 0;
    let total = subtotal + tax;
    let number = next_number(&st.pool, "quotes", "Q").await?;
    let id = new_id();
    let now = now_rfc3339();

    let mut tx = st.pool.begin().await?;
    let insert = sqlx::query(
        "INSERT INTO quotes (id, number, customer_id, status, subtotal_centavos, tax_centavos, \
                total_centavos, notes, valid_until, created_by, created_at, updated_at, sent_at) \
         VALUES ($1, $2, $3, 'draft', $4, $5, $6, $7, $8, $9, $10, $10, NULL)",
    )
    .bind(&id)
    .bind(&number)
    .bind(&body.customer_id)
    .bind(subtotal)
    .bind(tax)
    .bind(total)
    .bind(body.notes.as_deref())
    .bind(body.valid_until.as_deref())
    .bind(&auth_user.user_id)
    .bind(&now);
    let result = insert.execute(&mut *tx).await;
    if let Err(err) = result {
        if crate::error::is_unique_violation(&err) {
            return Err(AppError::Conflict("number collision; retry".to_string()));
        }
        return Err(AppError::Database(err));
    }
    insert_lines(&mut tx, "quote_lines", "quote_id", &id, &specs).await?;
    audit::append_in_tx(
        &mut tx,
        &AuditEvent::allowed(&auth_user.user_id, "quote.create", vec![id.clone()]),
    )
    .await?;
    tx.commit().await?;
    json_resp(
        StatusCode::CREATED,
        &load_quote(&st.pool, &id).await?,
        vec![],
    )
}

pub async fn update_quote(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<QuoteInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let existing = load_quote(&st.pool, &id).await?;
    if existing.status != QuoteStatus::Draft {
        return Err(AppError::Conflict(
            "only draft quotations can be edited".to_string(),
        ));
    }
    customer_exists(&st.pool, &body.customer_id).await?;
    if body.lines.is_empty() {
        return Err(AppError::Validation(vec![field(
            "lines",
            "a quotation needs at least one line",
        )]));
    }
    let mut specs = Vec::new();
    for input in &body.lines {
        validate_line_dims(input.width_mm, input.height_mm, input.quantity)?;
        let product_name =
            resolve_product_name(&st.pool, &input.product_id, &input.product_name).await?;
        specs.push(LineSpec {
            product_id: input.product_id.clone(),
            product_name,
            width_mm: input.width_mm,
            height_mm: input.height_mm,
            quantity: input.quantity,
            glass_thickness: input.glass_thickness.clone(),
            glass_type: input.glass_type.clone(),
            finish: input.finish.clone(),
            unit_price_centavos: input.unit_price_centavos,
            line_total_centavos: input.unit_price_centavos * input.quantity as i64,
            design_image_url: input.design_image_url.clone(),
            notes: input.notes.clone(),
        });
    }
    let subtotal: i64 = specs.iter().map(|s| s.line_total_centavos).sum();
    let total = subtotal; // tax 0 until confirmed rules
    let now = now_rfc3339();

    let mut tx = st.pool.begin().await?;
    sqlx::query("DELETE FROM quote_lines WHERE quote_id = $1")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE quotes SET customer_id = $2, subtotal_centavos = $3, tax_centavos = 0, \
                total_centavos = $4, notes = $5, valid_until = $6, updated_at = $7 \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(&body.customer_id)
    .bind(subtotal)
    .bind(total)
    .bind(body.notes.as_deref())
    .bind(body.valid_until.as_deref())
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    insert_lines(&mut tx, "quote_lines", "quote_id", &id, &specs).await?;
    audit::append_in_tx(
        &mut tx,
        &AuditEvent::allowed(&auth_user.user_id, "quote.update", vec![id.clone()]),
    )
    .await?;
    tx.commit().await?;
    json_resp(StatusCode::OK, &load_quote(&st.pool, &id).await?, vec![])
}

pub async fn duplicate_quote(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let source = load_quote(&st.pool, &id).await?;
    let number = next_number(&st.pool, "quotes", "Q").await?;
    let dup_id = new_id();
    let now = now_rfc3339();
    let mut tx = st.pool.begin().await?;
    sqlx::query(
        "INSERT INTO quotes (id, number, customer_id, status, subtotal_centavos, tax_centavos, \
                total_centavos, notes, valid_until, created_by, created_at, updated_at, sent_at) \
         VALUES ($1, $2, $3, 'draft', $4, 0, $5, $6, $7, $8, $9, $9, NULL)",
    )
    .bind(&dup_id)
    .bind(&number)
    .bind(&source.customer_id)
    .bind(source.subtotal_centavos)
    .bind(source.total_centavos)
    .bind(source.notes.as_deref())
    .bind(source.valid_until.as_deref())
    .bind(&auth_user.user_id)
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    for line in &source.lines {
        sqlx::query(
            "INSERT INTO quote_lines (id, quote_id, product_id, product_name, width_mm, \
                    height_mm, quantity, glass_thickness, glass_type, finish, \
                    unit_price_centavos, line_total_centavos, design_image_url, notes) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
        )
        .bind(new_id())
        .bind(&dup_id)
        .bind(&line.product_id)
        .bind(&line.product_name)
        .bind(line.width_mm)
        .bind(line.height_mm)
        .bind(line.quantity as i32)
        .bind(to_wire(&line.glass_thickness))
        .bind(to_wire(&line.glass_type))
        .bind(to_wire(&line.finish))
        .bind(line.unit_price_centavos)
        .bind(line.line_total_centavos)
        .bind(line.design_image_url.as_deref())
        .bind(line.notes.as_deref())
        .execute(&mut *tx)
        .await?;
    }
    audit::append_in_tx(
        &mut tx,
        &AuditEvent::allowed(
            &auth_user.user_id,
            "quote.duplicate",
            vec![id.clone(), dup_id.clone()],
        ),
    )
    .await?;
    tx.commit().await?;
    json_resp(
        StatusCode::CREATED,
        &load_quote(&st.pool, &dup_id).await?,
        vec![],
    )
}

pub async fn send_quote(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let existing = load_quote(&st.pool, &id).await?;
    if existing.status != QuoteStatus::Draft {
        return Err(AppError::Conflict(
            "only draft quotations can be sent".to_string(),
        ));
    }
    let now = now_rfc3339();
    sqlx::query("UPDATE quotes SET status = 'sent', sent_at = $2, updated_at = $2 WHERE id = $1")
        .bind(&id)
        .bind(&now)
        .execute(&st.pool)
        .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "quote.send", vec![id.clone()]),
    )
    .await?;
    json_resp(StatusCode::OK, &load_quote(&st.pool, &id).await?, vec![])
}

pub async fn convert_quote(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let quote = load_quote(&st.pool, &id).await?;
    if quote.status != QuoteStatus::Sent && quote.status != QuoteStatus::Accepted {
        return Err(AppError::Conflict(
            "only sent or accepted quotations can be converted".to_string(),
        ));
    }
    let billing = create_billing_from_quote(&st, &auth_user, &quote, None).await?;
    json_resp(StatusCode::CREATED, &billing, vec![])
}

pub async fn void_quote(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    let existing = load_quote(&st.pool, &id).await?;
    if existing.status == QuoteStatus::Voided || existing.status == QuoteStatus::Converted {
        return Err(AppError::Conflict(
            "this quotation cannot be voided".to_string(),
        ));
    }
    sqlx::query("UPDATE quotes SET status = 'voided', updated_at = $2 WHERE id = $1")
        .bind(&id)
        .bind(now_rfc3339())
        .execute(&st.pool)
        .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "quote.void", vec![id.clone()]),
    )
    .await?;
    json_resp(StatusCode::OK, &load_quote(&st.pool, &id).await?, vec![])
}

// ── Billing statements ───────────────────────────────────────────────────────

const BILLING_COLS: &str = "id, number, customer_id, quote_id, status, subtotal_centavos, \
                            tax_centavos, total_centavos, amount_paid_centavos, notes, \
                            issued_at, due_at, created_by, created_at, updated_at, \
                            approved_by, approved_at";

async fn load_billing(pool: &sqlx::PgPool, id: &str) -> Result<BillingStatement> {
    let row = sqlx::query(&format!(
        "SELECT {BILLING_COLS} FROM billing_statements WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(BillingStatement {
        id: row_str(&row, "id")?,
        number: row_str(&row, "number")?,
        customer_id: row_str(&row, "customer_id")?,
        quote_id: row_opt_str(&row, "quote_id")?,
        status: from_wire(&row_str(&row, "status")?),
        lines: load_billing_lines(pool, id).await?,
        subtotal_centavos: row_i64(&row, "subtotal_centavos")?,
        tax_centavos: row_i64(&row, "tax_centavos")?,
        total_centavos: row_i64(&row, "total_centavos")?,
        amount_paid_centavos: row_i64(&row, "amount_paid_centavos")?,
        notes: row_opt_str(&row, "notes")?,
        issued_at: row_opt_str(&row, "issued_at")?,
        due_at: row_opt_str(&row, "due_at")?,
        created_by: row_str(&row, "created_by")?,
        created_at: row_str(&row, "created_at")?,
        updated_at: row_str(&row, "updated_at")?,
        approved_by: row_opt_str(&row, "approved_by")?,
        approved_at: row_opt_str(&row, "approved_at")?,
    })
}

/// Shared: build a billing statement draft from quote lines.
async fn create_billing_from_quote(
    st: &AppState,
    auth_user: &auth::Auth,
    quote: &Quote,
    due_at: Option<&str>,
) -> Result<BillingStatement> {
    let number = next_number(&st.pool, "billing_statements", "BS").await?;
    let id = new_id();
    let now = now_rfc3339();
    let specs: Vec<LineSpec> = quote
        .lines
        .iter()
        .map(|line| LineSpec {
            product_id: line.product_id.clone(),
            product_name: line.product_name.clone(),
            width_mm: line.width_mm,
            height_mm: line.height_mm,
            quantity: line.quantity,
            glass_thickness: line.glass_thickness.clone(),
            glass_type: line.glass_type.clone(),
            finish: line.finish.clone(),
            unit_price_centavos: line.unit_price_centavos,
            line_total_centavos: line.line_total_centavos,
            design_image_url: line.design_image_url.clone(),
            notes: line.notes.clone(),
        })
        .collect();
    let subtotal: i64 = specs.iter().map(|s| s.line_total_centavos).sum();
    let total = subtotal; // tax 0 until confirmed rules

    let mut tx = st.pool.begin().await?;
    sqlx::query(
        "INSERT INTO billing_statements (id, number, customer_id, quote_id, status, \
                subtotal_centavos, tax_centavos, total_centavos, amount_paid_centavos, notes, \
                issued_at, due_at, created_by, created_at, updated_at, approved_by, approved_at) \
         VALUES ($1, $2, $3, $4, 'draft', $5, 0, $6, 0, $7, NULL, $8, $9, $10, $10, NULL, NULL)",
    )
    .bind(&id)
    .bind(&number)
    .bind(&quote.customer_id)
    .bind(&quote.id)
    .bind(subtotal)
    .bind(total)
    .bind(quote.notes.as_deref())
    .bind(due_at)
    .bind(&auth_user.user_id)
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    insert_lines(&mut tx, "billing_lines", "billing_id", &id, &specs).await?;
    sqlx::query("UPDATE quotes SET status = 'converted', updated_at = $2 WHERE id = $1")
        .bind(&quote.id)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    audit::append_in_tx(
        &mut tx,
        &AuditEvent::allowed(
            &auth_user.user_id,
            "billing.create_from_quote",
            vec![quote.id.clone(), id.clone()],
        ),
    )
    .await?;
    tx.commit().await?;
    load_billing(&st.pool, &id).await
}

pub async fn list_billing(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<BillingStatement>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {BILLING_COLS} FROM billing_statements ORDER BY created_at DESC"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        let id = row_str(row, "id")?;
        out.push(BillingStatement {
            id: id.clone(),
            number: row_str(row, "number")?,
            customer_id: row_str(row, "customer_id")?,
            quote_id: row_opt_str(row, "quote_id")?,
            status: from_wire(&row_str(row, "status")?),
            lines: load_billing_lines(&st.pool, &id).await?,
            subtotal_centavos: row_i64(row, "subtotal_centavos")?,
            tax_centavos: row_i64(row, "tax_centavos")?,
            total_centavos: row_i64(row, "total_centavos")?,
            amount_paid_centavos: row_i64(row, "amount_paid_centavos")?,
            notes: row_opt_str(row, "notes")?,
            issued_at: row_opt_str(row, "issued_at")?,
            due_at: row_opt_str(row, "due_at")?,
            created_by: row_str(row, "created_by")?,
            created_at: row_str(row, "created_at")?,
            updated_at: row_str(row, "updated_at")?,
            approved_by: row_opt_str(row, "approved_by")?,
            approved_at: row_opt_str(row, "approved_at")?,
        });
    }
    Ok(Json(out))
}

pub async fn get_billing(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<BillingStatement>> {
    auth::load_auth(&st.pool, &headers).await?;
    Ok(Json(load_billing(&st.pool, &id).await?))
}

pub async fn create_billing(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<BillingInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    customer_exists(&st.pool, &body.customer_id).await?;
    if let Some(quote_id) = &body.quote_id {
        let row = sqlx::query("SELECT id FROM quotes WHERE id = $1")
            .bind(quote_id)
            .fetch_optional(&st.pool)
            .await?;
        if row.is_none() {
            return Err(AppError::Unprocessable("unknown quote_id".to_string()));
        }
    }
    if body.lines.is_empty() {
        return Err(AppError::Validation(vec![field(
            "lines",
            "a billing statement needs at least one line",
        )]));
    }
    let mut specs = Vec::new();
    for input in &body.lines {
        validate_line_dims(input.width_mm, input.height_mm, input.quantity)?;
        let product_name =
            resolve_product_name(&st.pool, &input.product_id, &input.product_name).await?;
        specs.push(LineSpec {
            product_id: input.product_id.clone(),
            product_name,
            width_mm: input.width_mm,
            height_mm: input.height_mm,
            quantity: input.quantity,
            glass_thickness: input.glass_thickness.clone(),
            glass_type: input.glass_type.clone(),
            finish: input.finish.clone(),
            unit_price_centavos: input.unit_price_centavos,
            line_total_centavos: input.unit_price_centavos * input.quantity as i64,
            design_image_url: input.design_image_url.clone(),
            notes: input.notes.clone(),
        });
    }
    let subtotal: i64 = specs.iter().map(|s| s.line_total_centavos).sum();
    let total = subtotal; // tax 0 until confirmed rules
    let number = next_number(&st.pool, "billing_statements", "BS").await?;
    let id = new_id();
    let now = now_rfc3339();

    let mut tx = st.pool.begin().await?;
    sqlx::query(
        "INSERT INTO billing_statements (id, number, customer_id, quote_id, status, \
                subtotal_centavos, tax_centavos, total_centavos, amount_paid_centavos, notes, \
                issued_at, due_at, created_by, created_at, updated_at, approved_by, approved_at) \
         VALUES ($1, $2, $3, $4, 'draft', $5, 0, $6, 0, $7, NULL, $8, $9, $10, $10, NULL, NULL)",
    )
    .bind(&id)
    .bind(&number)
    .bind(&body.customer_id)
    .bind(body.quote_id.as_deref())
    .bind(subtotal)
    .bind(total)
    .bind(body.notes.as_deref())
    .bind(body.due_at.as_deref())
    .bind(&auth_user.user_id)
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    insert_lines(&mut tx, "billing_lines", "billing_id", &id, &specs).await?;
    audit::append_in_tx(
        &mut tx,
        &AuditEvent::allowed(&auth_user.user_id, "billing.create", vec![id.clone()]),
    )
    .await?;
    tx.commit().await?;
    json_resp(
        StatusCode::CREATED,
        &load_billing(&st.pool, &id).await?,
        vec![],
    )
}

pub async fn update_billing(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<BillingInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let existing = load_billing(&st.pool, &id).await?;
    if existing.status != BillingStatus::Draft {
        return Err(AppError::Conflict(
            "only draft billing statements can be edited".to_string(),
        ));
    }
    customer_exists(&st.pool, &body.customer_id).await?;
    if body.lines.is_empty() {
        return Err(AppError::Validation(vec![field(
            "lines",
            "a billing statement needs at least one line",
        )]));
    }
    let mut specs = Vec::new();
    for input in &body.lines {
        validate_line_dims(input.width_mm, input.height_mm, input.quantity)?;
        let product_name =
            resolve_product_name(&st.pool, &input.product_id, &input.product_name).await?;
        specs.push(LineSpec {
            product_id: input.product_id.clone(),
            product_name,
            width_mm: input.width_mm,
            height_mm: input.height_mm,
            quantity: input.quantity,
            glass_thickness: input.glass_thickness.clone(),
            glass_type: input.glass_type.clone(),
            finish: input.finish.clone(),
            unit_price_centavos: input.unit_price_centavos,
            line_total_centavos: input.unit_price_centavos * input.quantity as i64,
            design_image_url: input.design_image_url.clone(),
            notes: input.notes.clone(),
        });
    }
    let subtotal: i64 = specs.iter().map(|s| s.line_total_centavos).sum();
    let total = subtotal;
    let now = now_rfc3339();

    let mut tx = st.pool.begin().await?;
    sqlx::query("DELETE FROM billing_lines WHERE billing_id = $1")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE billing_statements SET customer_id = $2, quote_id = $3, subtotal_centavos = $4, \
                tax_centavos = 0, total_centavos = $5, notes = $6, due_at = $7, updated_at = $8 \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(&body.customer_id)
    .bind(body.quote_id.as_deref())
    .bind(subtotal)
    .bind(total)
    .bind(body.notes.as_deref())
    .bind(body.due_at.as_deref())
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    insert_lines(&mut tx, "billing_lines", "billing_id", &id, &specs).await?;
    audit::append_in_tx(
        &mut tx,
        &AuditEvent::allowed(&auth_user.user_id, "billing.update", vec![id.clone()]),
    )
    .await?;
    tx.commit().await?;
    json_resp(StatusCode::OK, &load_billing(&st.pool, &id).await?, vec![])
}

/// Raise an owner approval for a draft billing statement (status stays
/// draft until the owner approves).
pub async fn submit_billing(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    let existing = load_billing(&st.pool, &id).await?;
    if existing.status != BillingStatus::Draft {
        return Err(AppError::Conflict(
            "only draft billing statements can be submitted".to_string(),
        ));
    }
    let pending: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM approvals WHERE target_kind = 'billing_statement' AND target_id = $1 \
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
    super::routes_ops::insert_approval(&st.pool, &auth_user.user_id, "billing_statement", &id)
        .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "billing.submit", vec![id.clone()]),
    )
    .await?;
    json_resp(StatusCode::OK, &load_billing(&st.pool, &id).await?, vec![])
}

/// Owner only: send an approved billing statement.
pub async fn send_billing(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    let existing = load_billing(&st.pool, &id).await?;
    if existing.status != BillingStatus::Approved {
        return Err(AppError::Conflict(
            "only owner-approved billing statements can be sent".to_string(),
        ));
    }
    let now = now_rfc3339();
    sqlx::query(
        "UPDATE billing_statements SET status = 'sent', issued_at = $2, updated_at = $2 \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(&now)
    .execute(&st.pool)
    .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "billing.send", vec![id.clone()]),
    )
    .await?;
    json_resp(StatusCode::OK, &load_billing(&st.pool, &id).await?, vec![])
}

/// Owner only: void a billing statement that is not paid.
pub async fn void_billing(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    let existing = load_billing(&st.pool, &id).await?;
    if existing.status == BillingStatus::Voided || existing.status == BillingStatus::Paid {
        return Err(AppError::Conflict(
            "this billing statement cannot be voided".to_string(),
        ));
    }
    sqlx::query("UPDATE billing_statements SET status = 'voided', updated_at = $2 WHERE id = $1")
        .bind(&id)
        .bind(now_rfc3339())
        .execute(&st.pool)
        .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "billing.void", vec![id.clone()]),
    )
    .await?;
    json_resp(StatusCode::OK, &load_billing(&st.pool, &id).await?, vec![])
}
