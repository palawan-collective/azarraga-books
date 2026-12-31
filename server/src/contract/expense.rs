//! Expense drafts (plan: /expenses drafts). A draft becomes a posting
//! only through owner approval (plan: "Approve a posting" — owner only).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Centavos, Id, IsoDate, IsoDateTime};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ExpenseStatus {
    Draft,
    PendingApproval,
    Approved,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ExpenseDraft {
    pub id: Id,
    pub vendor_name: Option<String>,
    pub description: String,
    /// From the receipt/OCR when known; staff confirm it.
    pub amount_centavos: Option<Centavos>,
    pub category: Option<String>,
    pub expense_date: Option<IsoDate>,
    /// Receipt photos uploaded to /documents.
    pub receipt_document_ids: Vec<Id>,
    pub status: ExpenseStatus,
    pub created_by: Id,
    pub created_at: IsoDateTime,
    pub updated_at: IsoDateTime,
    pub submitted_at: Option<IsoDateTime>,
    /// Owner only (server-enforced).
    pub decided_by: Option<Id>,
    pub decided_at: Option<IsoDateTime>,
    pub decision_reason: Option<String>,
}

/// POST /expenses body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ExpenseDraftInput {
    pub vendor_name: Option<String>,
    pub description: String,
    pub amount_centavos: Option<Centavos>,
    pub category: Option<String>,
    pub expense_date: Option<IsoDate>,
    pub receipt_document_ids: Vec<Id>,
}
