//! /auth, /me, /users, /tax-profile.
//!
//! Owner-only: user management and the tax profile. Staff can never
//! approve — approvals live in routes_ops and are guarded there.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;

use crate::audit::{self, AuditEvent};
use crate::auth::{self, Auth};
use crate::contract::*;
use crate::error::AppError;
use crate::state::{AppState, now_rfc3339};

use super::{
    Result, cleared_cookies, csrf_cookie, field, from_wire, json_resp, no_content, row_bool,
    row_opt_str, row_str, session_cookie, to_wire,
};

async fn user_by_id(pool: &sqlx::PgPool, id: &str) -> Result<User> {
    let row =
        sqlx::query("SELECT id, email, name, role, active, created_at FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?
            .ok_or(AppError::NotFound)?;
    Ok(User {
        id: row_str(&row, "id")?,
        email: row_str(&row, "email")?,
        name: row_str(&row, "name")?,
        role: from_wire(&row_str(&row, "role")?),
        active: row_bool(&row, "active")?,
        created_at: row_str(&row, "created_at")?,
    })
}

pub async fn login(State(st): State<AppState>, Json(body): Json<LoginRequest>) -> Result<Response> {
    st.login_limiter.check(&body.email)?;
    let row = sqlx::query(
        "SELECT id, email, name, password_hash, role, active, created_at \
         FROM users WHERE email = $1",
    )
    .bind(&body.email)
    .fetch_optional(&st.pool)
    .await?;
    let Some(row) = row else {
        st.login_limiter.record_failure(&body.email);
        return Err(AppError::Unauthenticated);
    };
    let hash = row_str(&row, "password_hash")?;
    let active = row_bool(&row, "active")?;
    if !active || !auth::verify_password(&body.password, &hash) {
        st.login_limiter.record_failure(&body.email);
        return Err(AppError::Unauthenticated);
    }
    st.login_limiter.clear(&body.email);

    let user = User {
        id: row_str(&row, "id")?,
        email: row_str(&row, "email")?,
        name: row_str(&row, "name")?,
        role: from_wire(&row_str(&row, "role")?),
        active,
        created_at: row_str(&row, "created_at")?,
    };
    let (_session, token, csrf, expires_at) = auth::create_session(&st.pool, &user.id).await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&user.id, "auth.login", vec![user.id.clone()]),
    )
    .await?;
    let resp = AuthResponse {
        user,
        token: token.clone(),
        expires_at,
    };
    json_resp(
        StatusCode::OK,
        &resp,
        vec![session_cookie(&token), csrf_cookie(&csrf)],
    )
}

pub async fn logout(State(st): State<AppState>, headers: HeaderMap) -> Result<Response> {
    let auth_user: Auth = auth::require_mutating_auth(&st.pool, &headers).await?;
    auth::revoke_session(&st.pool, &headers).await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "auth.logout", vec![]),
    )
    .await?;
    no_content(cleared_cookies())
}

pub async fn me(State(st): State<AppState>, headers: HeaderMap) -> Result<Json<User>> {
    let auth_user = auth::load_auth(&st.pool, &headers).await?;
    Ok(Json(user_by_id(&st.pool, &auth_user.user_id).await?))
}

pub async fn list_users(State(st): State<AppState>, headers: HeaderMap) -> Result<Json<Vec<User>>> {
    let auth_user = auth::load_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    let rows = sqlx::query(
        "SELECT id, email, name, role, active, created_at FROM users ORDER BY created_at",
    )
    .fetch_all(&st.pool)
    .await?;
    let mut users = Vec::new();
    for row in &rows {
        users.push(User {
            id: row_str(row, "id")?,
            email: row_str(row, "email")?,
            name: row_str(row, "name")?,
            role: from_wire(&row_str(row, "role")?),
            active: row_bool(row, "active")?,
            created_at: row_str(row, "created_at")?,
        });
    }
    Ok(Json(users))
}

pub async fn create_user(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateUserRequest>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    if body.password.len() < 8 {
        return Err(AppError::Validation(vec![field(
            "password",
            "must be at least 8 characters",
        )]));
    }
    let hash = auth::hash_password(&body.password)?;
    let id = crate::state::new_id();
    let result = sqlx::query(
        "INSERT INTO users (id, email, name, password_hash, role, active, created_at) \
         VALUES ($1, $2, $3, $4, $5, TRUE, $6)",
    )
    .bind(&id)
    .bind(&body.email)
    .bind(&body.name)
    .bind(&hash)
    .bind(to_wire(&body.role))
    .bind(now_rfc3339())
    .execute(&st.pool)
    .await;
    match result {
        Ok(_) => {}
        Err(err) if crate::error::is_unique_violation(&err) => {
            return Err(AppError::Conflict("email already exists".to_string()));
        }
        Err(err) => return Err(AppError::Database(err)),
    }
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "user.create", vec![id.clone()]),
    )
    .await?;
    json_resp(
        StatusCode::CREATED,
        &user_by_id(&st.pool, &id).await?,
        vec![],
    )
}

pub async fn update_user(
    State(st): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<String>,
    Json(body): Json<UpdateUserRequest>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    let target = user_by_id(&st.pool, &id).await?;

    // The company keeps at least one active owner.
    let weakening = body.role == Some(Role::Staff) || body.active == Some(false);
    if target.role == Role::Owner && weakening {
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM users WHERE role = 'owner' AND active = TRUE")
                .fetch_one(&st.pool)
                .await?;
        if count <= 1 {
            return Err(AppError::Conflict(
                "cannot remove or demote the last owner".to_string(),
            ));
        }
    }

    sqlx::query(
        "UPDATE users SET name = COALESCE($2, name), role = COALESCE($3, role), \
                active = COALESCE($4, active) \
         WHERE id = $1",
    )
    .bind(&id)
    .bind(body.name.as_deref())
    .bind(body.role.as_ref().map(to_wire))
    .bind(body.active)
    .execute(&st.pool)
    .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(&auth_user.user_id, "user.update", vec![id.clone()]),
    )
    .await?;
    json_resp(StatusCode::OK, &user_by_id(&st.pool, &id).await?, vec![])
}

/// TIN masking: keep the last 4 characters only (docs/API.md §3.4).
fn mask_tin(tin: &Option<String>) -> Option<String> {
    tin.as_ref().map(|t| {
        if t.chars().count() <= 4 {
            "*".repeat(t.chars().count())
        } else {
            let visible: String = t
                .chars()
                .rev()
                .take(4)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            format!("{}{}", "*".repeat(t.chars().count() - 4), visible)
        }
    })
}

fn map_tax_profile(row: &sqlx::postgres::PgRow) -> Result<TaxProfile> {
    Ok(TaxProfile {
        id: row_str(row, "id")?,
        entity_type: from_wire(&row_str(row, "entity_type")?),
        tax_regime: from_wire(&row_str(row, "tax_regime")?),
        employee_count: super::row_u32(row, "employee_count")?,
        pay_frequency: from_wire(&row_str(row, "pay_frequency")?),
        offline_quote_required: row_bool(row, "offline_quote_required")?,
        legal_name: row_str(row, "legal_name")?,
        trade_name: row_opt_str(row, "trade_name")?,
        address: row_opt_str(row, "address")?,
        tin: mask_tin(&row_opt_str(row, "tin")?),
        rdo_code: row_opt_str(row, "rdo_code")?,
        email: row_opt_str(row, "email")?,
        contact_number: row_opt_str(row, "contact_number")?,
        updated_at: row_str(row, "updated_at")?,
    })
}

pub async fn get_tax_profile(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<TaxProfile>> {
    let auth_user = auth::load_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    let row = sqlx::query(
        "SELECT id, entity_type, tax_regime, employee_count, pay_frequency, \
                offline_quote_required, legal_name, trade_name, address, tin, rdo_code, \
                email, contact_number, updated_at \
         FROM tax_profile WHERE id = 'singleton'",
    )
    .fetch_optional(&st.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Json(map_tax_profile(&row)?))
}

pub async fn put_tax_profile(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<TaxProfileInput>,
) -> Result<Response> {
    let auth_user = auth::require_mutating_auth(&st.pool, &headers).await?;
    auth::require_owner(&auth_user)?;
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO tax_profile (id, entity_type, tax_regime, employee_count, pay_frequency, \
                offline_quote_required, legal_name, trade_name, address, tin, rdo_code, \
                email, contact_number, updated_at) \
         VALUES ('singleton', $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) \
         ON CONFLICT (id) DO UPDATE SET \
            entity_type = EXCLUDED.entity_type, tax_regime = EXCLUDED.tax_regime, \
            employee_count = EXCLUDED.employee_count, pay_frequency = EXCLUDED.pay_frequency, \
            offline_quote_required = EXCLUDED.offline_quote_required, \
            legal_name = EXCLUDED.legal_name, trade_name = EXCLUDED.trade_name, \
            address = EXCLUDED.address, tin = EXCLUDED.tin, rdo_code = EXCLUDED.rdo_code, \
            email = EXCLUDED.email, contact_number = EXCLUDED.contact_number, \
            updated_at = EXCLUDED.updated_at",
    )
    .bind(to_wire(&body.entity_type))
    .bind(to_wire(&body.tax_regime))
    .bind(body.employee_count as i32)
    .bind(to_wire(&body.pay_frequency))
    .bind(body.offline_quote_required)
    .bind(&body.legal_name)
    .bind(body.trade_name.as_deref())
    .bind(body.address.as_deref())
    .bind(body.tin.as_deref())
    .bind(body.rdo_code.as_deref())
    .bind(body.email.as_deref())
    .bind(body.contact_number.as_deref())
    .bind(&now)
    .execute(&st.pool)
    .await?;
    audit::append(
        &st.pool,
        &AuditEvent::allowed(
            &auth_user.user_id,
            "tax_profile.update",
            vec!["singleton".into()],
        ),
    )
    .await?;
    let row = sqlx::query(
        "SELECT id, entity_type, tax_regime, employee_count, pay_frequency, \
                offline_quote_required, legal_name, trade_name, address, tin, rdo_code, \
                email, contact_number, updated_at \
         FROM tax_profile WHERE id = 'singleton'",
    )
    .fetch_one(&st.pool)
    .await?;
    json_resp(StatusCode::OK, &map_tax_profile(&row)?, vec![])
}
