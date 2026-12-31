//! /customers and /catalog (staff and owner).

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;

use crate::audit::{self, AuditEvent};
use crate::auth;
use crate::contract::*;
use crate::error::AppError;
use crate::state::{AppState, new_id, now_rfc3339};

use super::{Result, field, json_resp, row_bool, row_opt_i64, row_opt_str, row_str};

// ── Customers ────────────────────────────────────────────────────────────────

fn map_customer(row: &sqlx::postgres::PgRow) -> Result<Customer> {
    Ok(Customer {
        id: row_str(row, "id")?,
        name: row_str(row, "name")?,
        contact_name: row_opt_str(row, "contact_name")?,
        phone: row_opt_str(row, "phone")?,
        email: row_opt_str(row, "email")?,
        address: row_opt_str(row, "address")?,
        notes: row_opt_str(row, "notes")?,
        created_at: row_str(row, "created_at")?,
    })
}

const CUSTOMER_COLS: &str = "id, name, contact_name, phone, email, address, notes, created_at";

pub async fn list_customers(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Customer>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {CUSTOMER_COLS} FROM customers ORDER BY name"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(map_customer(row)?);
    }
    Ok(Json(out))
}

pub async fn get_customer(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Customer>> {
    auth::load_auth(&st.pool, &headers).await?;
    let row = sqlx::query(&format!(
        "SELECT {CUSTOMER_COLS} FROM customers WHERE id = $1"
    ))
    .bind(&id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Json(map_customer(&row)?))
}

pub async fn create_customer(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CustomerInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::Validation(vec![field(
            "name",
            "must not be empty",
        )]));
    }
    let id = new_id();
    sqlx::query(
        "INSERT INTO customers (id, name, contact_name, phone, email, address, notes, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(&id)
    .bind(&body.name)
    .bind(body.contact_name.as_deref())
    .bind(body.phone.as_deref())
    .bind(body.email.as_deref())
    .bind(body.address.as_deref())
    .bind(body.notes.as_deref())
    .bind(now_rfc3339())
    .execute(&st.pool)
    .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "customer.create", vec![id.clone()]),
    )
    .await?;
    let row = sqlx::query(&format!(
        "SELECT {CUSTOMER_COLS} FROM customers WHERE id = $1"
    ))
    .bind(&id)
    .fetch_one(&st.pool)
    .await?;
    json_resp(StatusCode::CREATED, &map_customer(&row)?, vec![])
}

pub async fn update_customer(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<CustomerInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::Validation(vec![field(
            "name",
            "must not be empty",
        )]));
    }
    let result = sqlx::query(
        "UPDATE customers SET name = $2, contact_name = $3, phone = $4, email = $5, \
                address = $6, notes = $7 \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(&body.name)
    .bind(body.contact_name.as_deref())
    .bind(body.phone.as_deref())
    .bind(body.email.as_deref())
    .bind(body.address.as_deref())
    .bind(body.notes.as_deref())
    .execute(&st.pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "customer.update", vec![id.clone()]),
    )
    .await?;
    let row = sqlx::query(&format!(
        "SELECT {CUSTOMER_COLS} FROM customers WHERE id = $1"
    ))
    .bind(&id)
    .fetch_one(&st.pool)
    .await?;
    json_resp(StatusCode::OK, &map_customer(&row)?, vec![])
}

// ── Catalog (products) ───────────────────────────────────────────────────────

fn map_product(row: &sqlx::postgres::PgRow) -> Result<Product> {
    Ok(Product {
        id: row_str(row, "id")?,
        category: row_str(row, "category")?,
        product_type: row_str(row, "product_type")?,
        series: row_str(row, "series")?,
        name: row_str(row, "name")?,
        description: row_opt_str(row, "description")?,
        images: super::row_json(row, "images")?,
        base_unit_price_centavos: row_opt_i64(row, "base_unit_price_centavos")?,
        active: row_bool(row, "active")?,
        created_at: row_str(row, "created_at")?,
        updated_at: row_str(row, "updated_at")?,
    })
}

const PRODUCT_COLS: &str = "id, category, product_type, series, name, description, images, \
                            base_unit_price_centavos, active, created_at, updated_at";

pub async fn list_products(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Product>>> {
    auth::load_auth(&st.pool, &headers).await?;
    let rows = sqlx::query(&format!(
        "SELECT {PRODUCT_COLS} FROM products ORDER BY category, series, name"
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut out = Vec::new();
    for row in &rows {
        out.push(map_product(row)?);
    }
    Ok(Json(out))
}

pub async fn get_product(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Product>> {
    auth::load_auth(&st.pool, &headers).await?;
    let row = sqlx::query(&format!(
        "SELECT {PRODUCT_COLS} FROM products WHERE id = $1"
    ))
    .bind(&id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Json(map_product(&row)?))
}

pub async fn create_product(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ProductInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::Validation(vec![field(
            "name",
            "must not be empty",
        )]));
    }
    let id = new_id();
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO products (id, category, product_type, series, name, description, images, \
                base_unit_price_centavos, active, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)",
    )
    .bind(&id)
    .bind(&body.category)
    .bind(&body.product_type)
    .bind(&body.series)
    .bind(&body.name)
    .bind(body.description.as_deref())
    .bind(serde_json::to_value(&body.images)?)
    .bind(body.base_unit_price_centavos)
    .bind(body.active)
    .bind(&now)
    .execute(&st.pool)
    .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "product.create", vec![id.clone()]),
    )
    .await?;
    let row = sqlx::query(&format!(
        "SELECT {PRODUCT_COLS} FROM products WHERE id = $1"
    ))
    .bind(&id)
    .fetch_one(&st.pool)
    .await?;
    json_resp(StatusCode::CREATED, &map_product(&row)?, vec![])
}

pub async fn update_product(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<ProductInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    if body.name.trim().is_empty() {
        return Err(AppError::Validation(vec![field(
            "name",
            "must not be empty",
        )]));
    }
    let result = sqlx::query(
        "UPDATE products SET category = $2, product_type = $3, series = $4, name = $5, \
                description = $6, images = $7, base_unit_price_centavos = $8, active = $9, \
                updated_at = $10 \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(&body.category)
    .bind(&body.product_type)
    .bind(&body.series)
    .bind(&body.name)
    .bind(body.description.as_deref())
    .bind(serde_json::to_value(&body.images)?)
    .bind(body.base_unit_price_centavos)
    .bind(body.active)
    .bind(now_rfc3339())
    .execute(&st.pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "product.update", vec![id.clone()]),
    )
    .await?;
    let row = sqlx::query(&format!(
        "SELECT {PRODUCT_COLS} FROM products WHERE id = $1"
    ))
    .bind(&id)
    .fetch_one(&st.pool)
    .await?;
    json_resp(StatusCode::OK, &map_product(&row)?, vec![])
}
