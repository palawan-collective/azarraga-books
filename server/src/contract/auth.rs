//! Auth, users and roles (contract only — no auth implementation in 1a).
//!
//! Login is required on every page and endpoint (plan security section).
//! Sessions expire and rotate; passwords are hashed server-side and
//! never returned.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Id, IsoDateTime};

/// Two roles only (plan approvals table). Staff can never approve: the
/// server enforces this, not the screen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Staff,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct User {
    pub id: Id,
    pub email: String,
    pub name: String,
    pub role: Role,
    pub active: bool,
    pub created_at: IsoDateTime,
}

/// POST /auth/login body.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// POST /auth/login response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct AuthResponse {
    pub user: User,
    /// Session bearer token, sent as `Authorization: Bearer <token>`.
    pub token: String,
    pub expires_at: IsoDateTime,
}

/// POST /users body (owner only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CreateUserRequest {
    pub email: String,
    pub name: String,
    /// Hashed server-side; never echoed back.
    pub password: String,
    pub role: Role,
}

/// PATCH /users/{id} body (owner only). All fields optional.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub role: Option<Role>,
    pub active: Option<bool>,
}
