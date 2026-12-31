//! Home page and monthly summary (plan home: next deadlines, documents
//! ready to download, items waiting for approval).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::approval::ApprovalSummary;
use super::common::{Centavos, YearMonth};
use super::deadline::Deadline;
use super::document::DocumentSummary;

/// Dashboard totals for one month (plan: sales, expenses, unpaid,
/// taxes). Server-computed in centavos.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct MonthlySummary {
    pub month: YearMonth,
    pub sales_centavos: Centavos,
    pub expenses_centavos: Centavos,
    pub unpaid_centavos: Centavos,
    pub taxes_centavos: Centavos,
}

/// GET /home response. `pending_approvals` is populated for the owner
/// only (server filters it for staff).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct HomeResponse {
    /// Next three deadlines, each marked confirmed or unconfirmed.
    pub next_deadlines: Vec<Deadline>,
    /// Documents ready to download.
    pub ready_documents: Vec<DocumentSummary>,
    /// Owner only; empty for staff.
    pub pending_approvals: Vec<ApprovalSummary>,
    pub month: MonthlySummary,
}
