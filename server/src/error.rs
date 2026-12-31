//! The single error type. Every failure becomes an `ErrorEnvelope`
//! (docs/API.md §2) — codes are stable, messages never leak secrets.

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::contract::{ErrorBody, ErrorEnvelope, FieldError};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("validation failed")]
    Validation(Vec<FieldError>),
    #[error("unauthenticated")]
    Unauthenticated,
    #[error("forbidden")]
    Forbidden,
    #[error("not found")]
    NotFound,
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Unprocessable(String),
    #[error("rate limited")]
    RateLimited,
    #[error("{0}")]
    RuleUnconfirmed(String),
    #[error("{0}")]
    NotImplemented(String),
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("io error")]
    Io(#[from] std::io::Error),
    #[error("crypto error")]
    Crypto(String),
    #[error("serialization error")]
    Serialize(#[from] serde_json::Error),
    #[error("internal error")]
    Internal(String),
    #[error("internal error")]
    Http(#[from] axum::http::Error),
    #[error("upload could not be read")]
    Upload(#[from] axum::extract::multipart::MultipartError),
}

impl AppError {
    fn code(&self) -> &'static str {
        match self {
            AppError::Validation(_) => "validation_failed",
            AppError::Unauthenticated => "unauthenticated",
            AppError::Forbidden => "forbidden",
            AppError::NotFound => "not_found",
            AppError::Conflict(_) => "conflict",
            AppError::Unprocessable(_) => "unprocessable",
            AppError::RateLimited => "rate_limited",
            AppError::RuleUnconfirmed(_) => "rule_unconfirmed",
            AppError::NotImplemented(_) => "not_implemented",
            AppError::Upload(_) => "validation_failed",
            AppError::Database(_)
            | AppError::Io(_)
            | AppError::Crypto(_)
            | AppError::Serialize(_)
            | AppError::Internal(_)
            | AppError::Http(_) => "internal",
        }
    }

    fn status(&self) -> StatusCode {
        match self {
            AppError::Validation(_) => StatusCode::BAD_REQUEST,
            AppError::Unauthenticated => StatusCode::UNAUTHORIZED,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::Unprocessable(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            AppError::RuleUnconfirmed(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::NotImplemented(_) => StatusCode::NOT_IMPLEMENTED,
            AppError::Upload(_) => StatusCode::BAD_REQUEST,
            AppError::Database(_)
            | AppError::Io(_)
            | AppError::Crypto(_)
            | AppError::Serialize(_)
            | AppError::Internal(_)
            | AppError::Http(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Public message: internal failures stay generic.
    fn public_message(&self) -> String {
        match self {
            AppError::Validation(_) => "Request body failed validation.".to_string(),
            AppError::Unauthenticated => "Sign in to continue.".to_string(),
            AppError::Forbidden => "Not allowed for your role.".to_string(),
            AppError::NotFound => "Not found.".to_string(),
            AppError::RateLimited => "Too many attempts. Try again later.".to_string(),
            AppError::Upload(_) => "The upload could not be read.".to_string(),
            AppError::Database(_)
            | AppError::Io(_)
            | AppError::Crypto(_)
            | AppError::Serialize(_)
            | AppError::Internal(_)
            | AppError::Http(_) => "Something went wrong on our side.".to_string(),
            other => other.to_string(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = ErrorEnvelope {
            error: ErrorBody {
                code: self.code().to_string(),
                message: self.public_message(),
                details: match &self {
                    AppError::Validation(fields) => Some(fields.clone()),
                    _ => None,
                },
            },
        };
        (self.status(), Json(body)).into_response()
    }
}

/// True when the error is a PostgreSQL unique-violation (SQLSTATE 23505).
pub fn is_unique_violation(err: &sqlx::Error) -> bool {
    match err {
        sqlx::Error::Database(db) => db.code().as_deref() == Some("23505"),
        _ => false,
    }
}
