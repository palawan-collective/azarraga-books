//! The Axum router: every endpoint from docs/API.md, wired to the
//! contract types. PostgreSQL only.

pub mod routes_auth;
pub mod routes_money;
pub mod routes_ops;
pub mod routes_quotes;
pub mod routes_records;

use axum::{
    Router,
    http::StatusCode,
    response::Response,
    routing::{get, patch, post},
};
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::auth;
use crate::error::AppError;
use crate::state::AppState;

pub type Result<T> = std::result::Result<T, AppError>;

/// Upload size cap (20 MiB). Larger uploads answer 413.
pub const MAX_UPLOAD_BYTES: usize = 20 * 1024 * 1024;

pub fn field(field: &str, message: &str) -> crate::contract::FieldError {
    crate::contract::FieldError {
        field: field.to_string(),
        message: message.to_string(),
    }
}

pub fn json_resp<T: serde::Serialize>(
    status: StatusCode,
    value: &T,
    cookies: Vec<String>,
) -> Result<Response> {
    let mut builder = Response::builder()
        .status(status)
        .header(axum::http::header::CONTENT_TYPE, "application/json");
    for cookie in cookies {
        builder = builder.header(axum::http::header::SET_COOKIE, cookie);
    }
    Ok(builder.body(axum::body::Body::from(serde_json::to_vec(value)?))?)
}

/// 204 with cookies (logout).
pub fn no_content(cookies: Vec<String>) -> Result<Response> {
    let mut builder = Response::builder().status(StatusCode::NO_CONTENT);
    for cookie in cookies {
        builder = builder.header(axum::http::header::SET_COOKIE, cookie);
    }
    Ok(builder.body(axum::body::Body::from(Vec::<u8>::new()))?)
}

pub fn session_cookie(token: &str) -> String {
    format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
        auth::SESSION_COOKIE,
        token,
        auth::SESSION_TTL_SECONDS
    )
}

pub fn csrf_cookie(csrf: &str) -> String {
    format!(
        "{}={}; Path=/; SameSite=Lax; Max-Age={}",
        auth::CSRF_COOKIE,
        csrf,
        auth::SESSION_TTL_SECONDS
    )
}

pub fn cleared_cookies() -> Vec<String> {
    vec![
        format!(
            "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0",
            auth::SESSION_COOKIE
        ),
        format!("{}=; Path=/; SameSite=Lax; Max-Age=0", auth::CSRF_COOKIE),
    ]
}

/// DB value → contract enum. The schema CHECK constraints guarantee the
/// stored value is a valid wire value; DB values are plain snake_case
/// strings, so they are quoted before serde parses them. This cannot fail
/// in practice.
pub fn from_wire<T: serde::de::DeserializeOwned>(value: &str) -> T {
    serde_json::from_str(&format!("\"{value}\""))
        .expect("DB CHECK constraints guarantee a valid wire value")
}

/// Contract enum → DB value.
pub fn to_wire<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value)
        .expect("contract types always serialize")
        .trim_matches('"')
        .to_string()
}

// ── Row helpers ──────────────────────────────────────────────────────────────

pub fn row_str(row: &PgRow, col: &str) -> Result<String> {
    row.try_get(col).map_err(AppError::Database)
}

pub fn row_opt_str(row: &PgRow, col: &str) -> Result<Option<String>> {
    row.try_get(col).map_err(AppError::Database)
}

pub fn row_i64(row: &PgRow, col: &str) -> Result<i64> {
    row.try_get(col).map_err(AppError::Database)
}

pub fn row_opt_i64(row: &PgRow, col: &str) -> Result<Option<i64>> {
    row.try_get(col).map_err(AppError::Database)
}

pub fn row_bool(row: &PgRow, col: &str) -> Result<bool> {
    row.try_get(col).map_err(AppError::Database)
}

pub fn row_u32(row: &PgRow, col: &str) -> Result<u32> {
    let v: i32 = row.try_get(col).map_err(AppError::Database)?;
    v.try_into()
        .map_err(|_| AppError::Internal(format!("column {col} out of range")))
}

pub fn row_u64(row: &PgRow, col: &str) -> Result<u64> {
    let v: i64 = row.try_get(col).map_err(AppError::Database)?;
    v.try_into()
        .map_err(|_| AppError::Internal(format!("column {col} out of range")))
}

pub fn row_json<T: serde::de::DeserializeOwned>(row: &PgRow, col: &str) -> Result<T> {
    let value: serde_json::Value = row.try_get(col).map_err(AppError::Database)?;
    serde_json::from_value(value).map_err(AppError::Serialize)
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/auth/login", post(routes_auth::login))
        .route("/auth/logout", post(routes_auth::logout))
        .route("/me", get(routes_auth::me))
        .route(
            "/users",
            get(routes_auth::list_users).post(routes_auth::create_user),
        )
        .route("/users/{id}", patch(routes_auth::update_user))
        .route(
            "/tax-profile",
            get(routes_auth::get_tax_profile).put(routes_auth::put_tax_profile),
        )
        .route(
            "/customers",
            get(routes_records::list_customers).post(routes_records::create_customer),
        )
        .route(
            "/customers/{id}",
            get(routes_records::get_customer).patch(routes_records::update_customer),
        )
        .route(
            "/catalog",
            get(routes_records::list_products).post(routes_records::create_product),
        )
        .route(
            "/catalog/{id}",
            get(routes_records::get_product).patch(routes_records::update_product),
        )
        .route(
            "/quotes",
            get(routes_quotes::list_quotes).post(routes_quotes::create_quote),
        )
        .route(
            "/quotes/{id}",
            get(routes_quotes::get_quote).patch(routes_quotes::update_quote),
        )
        .route(
            "/quotes/{id}/duplicate",
            post(routes_quotes::duplicate_quote),
        )
        .route("/quotes/{id}/send", post(routes_quotes::send_quote))
        .route("/quotes/{id}/convert", post(routes_quotes::convert_quote))
        .route("/quotes/{id}/void", post(routes_quotes::void_quote))
        .route(
            "/billing",
            get(routes_quotes::list_billing).post(routes_quotes::create_billing),
        )
        .route(
            "/billing/{id}",
            get(routes_quotes::get_billing).patch(routes_quotes::update_billing),
        )
        .route("/billing/{id}/submit", post(routes_quotes::submit_billing))
        .route("/billing/{id}/send", post(routes_quotes::send_billing))
        .route("/billing/{id}/void", post(routes_quotes::void_billing))
        .route(
            "/payments",
            get(routes_money::list_payments).post(routes_money::create_payment),
        )
        .route("/payments/{id}", get(routes_money::get_payment))
        .route(
            "/documents",
            get(routes_money::list_documents).post(routes_money::upload_document),
        )
        .route(
            "/documents/{id}/download",
            get(routes_money::download_document),
        )
        .route(
            "/expenses",
            get(routes_money::list_expenses).post(routes_money::create_expense),
        )
        .route(
            "/expenses/{id}",
            get(routes_money::get_expense).patch(routes_money::update_expense),
        )
        .route("/expenses/{id}/submit", post(routes_money::submit_expense))
        .route("/approvals", get(routes_ops::list_approvals))
        .route(
            "/approvals/{id}/decision",
            post(routes_ops::decide_approval),
        )
        .route(
            "/ledger/reports/trial-balance",
            get(routes_ops::trial_balance),
        )
        .route("/deadlines", get(routes_ops::list_deadlines))
        .route("/deadlines/{id}", get(routes_ops::get_deadline))
        .route(
            "/payroll-runs",
            get(routes_ops::list_payroll).post(routes_ops::create_payroll),
        )
        .route("/payroll-runs/{id}", get(routes_ops::get_payroll))
        .route("/forms", get(routes_ops::list_forms))
        .route("/forms/{code}/preview", get(routes_ops::preview_form))
        .route("/chat", post(routes_ops::chat_stub))
        .route("/home", get(routes_ops::home))
        .layer(tower_http::limit::RequestBodyLimitLayer::new(
            MAX_UPLOAD_BYTES,
        ))
        .with_state(state)
}
