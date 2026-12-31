//! Shared scalar types and the error envelope.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Money is whole centavos (`i64`). Never floating point (AGENTS.md).
/// Every monetary value in the API is an integer count of centavos
/// (PHP 1.00 = 100 centavos).
pub type Centavos = i64;

/// ISO-8601 calendar date, `YYYY-MM-DD`.
pub type IsoDate = String;

/// ISO-8601 / RFC 3339 UTC datetime, e.g. `2027-01-15T08:00:00Z`.
pub type IsoDateTime = String;

/// A calendar month, `YYYY-MM`.
pub type YearMonth = String;

/// Record id — a server-assigned ULID-like string.
pub type Id = String;

/// Every error response uses this envelope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ErrorEnvelope {
    pub error: ErrorBody,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ErrorBody {
    /// Stable machine-readable code (see [`error_codes`]).
    pub code: String,
    /// Human-readable message. Safe to display; never contains secrets.
    pub message: String,
    /// Per-field problems, when a request body failed validation.
    pub details: Option<Vec<FieldError>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct FieldError {
    /// Dotted field path, e.g. `lines[0].unit_price_centavos`.
    pub field: String,
    pub message: String,
}

/// Stable error codes used across the API.
pub mod error_codes {
    pub const VALIDATION_FAILED: &str = "validation_failed";
    pub const UNAUTHENTICATED: &str = "unauthenticated";
    pub const FORBIDDEN: &str = "forbidden";
    pub const NOT_FOUND: &str = "not_found";
    pub const CONFLICT: &str = "conflict";
    pub const UNPROCESSABLE: &str = "unprocessable";
    pub const RATE_LIMITED: &str = "rate_limited";
    /// A rate, deadline or form rule is not confirmed by the accountant
    /// yet (the `rules/` gate). The app shows such entries as unconfirmed;
    /// it never guesses a value.
    pub const RULE_UNCONFIRMED: &str = "rule_unconfirmed";
}
