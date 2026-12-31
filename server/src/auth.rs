//! Auth: hashed passwords (Argon2id), sessions, CSRF, login rate
//! limiting, owner/staff enforcement.
//!
//! Staff can never approve — `require_owner` guards every approval and
//! owner-only route. The server enforces this, not the screen
//! (AGENTS.md).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use sqlx::{PgPool, Row};

use crate::contract::Role;
use crate::error::AppError;
use crate::state::{new_id, now_rfc3339};

// ── Passwords ────────────────────────────────────────────────────────────────

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut argon2::password_hash::rand_core::OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| AppError::Crypto(e.to_string()))?;
    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

// ── Sessions ─────────────────────────────────────────────────────────────────

pub const SESSION_COOKIE: &str = "az_session";
pub const CSRF_COOKIE: &str = "az_csrf";
pub const SESSION_TTL_SECONDS: i64 = 12 * 3600;

fn random_hex(bytes: usize) -> String {
    use rand::RngCore;
    let mut buf = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut buf);
    hex::encode(buf)
}

fn token_hash(token: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn expires_at() -> String {
    crate::state::rfc3339_from_now(SESSION_TTL_SECONDS)
}

pub struct Session {
    pub session_id: String,
    pub user_id: String,
    pub csrf_token: String,
}

/// Creates a session; returns it plus the bearer token (sent as the
/// `az_session` cookie), the CSRF token (readable `az_csrf` cookie,
/// echoed in `X-CSRF-Token` on mutations) and the expiry timestamp.
pub async fn create_session(
    pool: &PgPool,
    user_id: &str,
) -> Result<(Session, String, String, String), AppError> {
    let token = random_hex(32);
    let csrf = random_hex(16);
    let session_id = new_id();
    let expires = expires_at();
    sqlx::query(
        "INSERT INTO sessions (id, user_id, token_hash, csrf_token, created_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&session_id)
    .bind(user_id)
    .bind(token_hash(&token))
    .bind(&csrf)
    .bind(now_rfc3339())
    .bind(&expires)
    .execute(pool)
    .await?;
    Ok((
        Session {
            session_id,
            user_id: user_id.to_string(),
            csrf_token: csrf.clone(),
        },
        token,
        csrf,
        expires,
    ))
}

pub fn parse_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let value = headers.get(axum::http::header::COOKIE)?.to_str().ok()?;
    for part in value.split(';') {
        if let Some((k, v)) = part.split_once('=')
            && k.trim() == name
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

#[derive(Clone, Debug)]
pub struct Auth {
    pub session_id: String,
    pub user_id: String,
    pub email: String,
    pub name: String,
    pub role: Role,
    pub csrf_token: String,
}

fn parse_role(value: &str) -> Result<Role, AppError> {
    match value {
        "owner" => Ok(Role::Owner),
        "staff" => Ok(Role::Staff),
        _ => Err(AppError::Internal("unknown role in session".to_string())),
    }
}

/// Loads the signed-in person from the `az_session` cookie.
pub async fn load_auth(pool: &PgPool, headers: &HeaderMap) -> Result<Auth, AppError> {
    let token = parse_cookie(headers, SESSION_COOKIE).ok_or(AppError::Unauthenticated)?;
    let row = sqlx::query(
        "SELECT s.id AS session_id, s.csrf_token, s.expires_at, s.revoked_at, \
                u.id AS user_id, u.email, u.name, u.role, u.active \
         FROM sessions s JOIN users u ON u.id = s.user_id \
         WHERE s.token_hash = $1",
    )
    .bind(token_hash(&token))
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Err(AppError::Unauthenticated);
    };
    let revoked: Option<String> = row.try_get("revoked_at").map_err(AppError::Database)?;
    let expires: String = row.try_get("expires_at").map_err(AppError::Database)?;
    let active: bool = row.try_get("active").map_err(AppError::Database)?;
    let role_str: String = row.try_get("role").map_err(AppError::Database)?;
    if revoked.is_some() || !active || expires <= now_rfc3339() {
        return Err(AppError::Unauthenticated);
    }
    Ok(Auth {
        session_id: row.try_get("session_id").map_err(AppError::Database)?,
        csrf_token: row.try_get("csrf_token").map_err(AppError::Database)?,
        user_id: row.try_get("user_id").map_err(AppError::Database)?,
        email: row.try_get("email").map_err(AppError::Database)?,
        name: row.try_get("name").map_err(AppError::Database)?,
        role: parse_role(&role_str)?,
    })
}

/// For mutating requests: session + matching `X-CSRF-Token` header.
pub async fn require_mutating_auth(pool: &PgPool, headers: &HeaderMap) -> Result<Auth, AppError> {
    let auth = load_auth(pool, headers).await?;
    let presented = headers
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Forbidden)?;
    if presented != auth.csrf_token {
        return Err(AppError::Forbidden);
    }
    Ok(auth)
}

pub fn require_owner(auth: &Auth) -> Result<(), AppError> {
    if auth.role != Role::Owner {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

/// Revokes the session behind the request cookie (logout).
pub async fn revoke_session(pool: &PgPool, headers: &HeaderMap) -> Result<(), AppError> {
    let Some(token) = parse_cookie(headers, SESSION_COOKIE) else {
        return Err(AppError::Unauthenticated);
    };
    sqlx::query("UPDATE sessions SET revoked_at = $1 WHERE token_hash = $2")
        .bind(now_rfc3339())
        .bind(token_hash(&token))
        .execute(pool)
        .await?;
    Ok(())
}

// ── Login rate limit ─────────────────────────────────────────────────────────

/// Fixed-window counter per email: 5 failures per 15 minutes.
#[derive(Clone, Default)]
pub struct LoginLimiter {
    inner: std::sync::Arc<std::sync::Mutex<HashMap<String, (u32, Instant)>>>,
}

const MAX_FAILURES: u32 = 5;
const WINDOW: Duration = Duration::from_secs(15 * 60);

impl LoginLimiter {
    pub fn check(&self, key: &str) -> Result<(), AppError> {
        let map = self.inner.lock().expect("login limiter lock");
        let now = Instant::now();
        if let Some((count, started)) = map.get(key) {
            let fresh = now.duration_since(*started) < WINDOW;
            if fresh && *count >= MAX_FAILURES {
                return Err(AppError::RateLimited);
            }
        }
        Ok(())
    }

    pub fn record_failure(&self, key: &str) {
        let mut map = self.inner.lock().expect("login limiter lock");
        let now = Instant::now();
        let entry = map.entry(key.to_string()).or_insert((0, now));
        if now.duration_since(entry.1) >= WINDOW {
            entry.0 = 0;
            entry.1 = now;
        }
        entry.0 += 1;
    }

    pub fn clear(&self, key: &str) {
        self.inner.lock().expect("login limiter lock").remove(key);
    }
}
