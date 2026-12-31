//! Private file storage (plan: documents upload/download).
//!
//! Document kinds are `quotation` and `billing_statement` only —
//! never "official invoice" (plan naming rule, owner decision
//! 2026-12-31). Uploaded files are private; downloads are authorized
//! per user.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Id, IsoDateTime};

/// The only two document kinds. There is deliberately no invoice kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    Quotation,
    BillingStatement,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Document {
    pub id: Id,
    pub kind: DocumentKind,
    /// The quotation or billing statement this file belongs to.
    pub ref_id: Id,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: u64,
    pub uploaded_by: Id,
    pub created_at: IsoDateTime,
}

/// Compact form used on the home page ("documents ready to download").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct DocumentSummary {
    pub id: Id,
    pub kind: DocumentKind,
    pub ref_id: Id,
    pub file_name: String,
    pub created_at: IsoDateTime,
}
