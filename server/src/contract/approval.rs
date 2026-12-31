//! Approvals (plan approvals table). Owner approves postings, billing
//! statements, payroll and tax forms; staff never approve — the server
//! enforces this, not the screen.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Id, IsoDateTime};

/// What an approval request is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalTargetKind {
    Posting,
    BillingStatement,
    PayrollRun,
    TaxForm,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ApprovalTarget {
    pub kind: ApprovalTargetKind,
    pub id: Id,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approved,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Approval {
    pub id: Id,
    pub target: ApprovalTarget,
    pub status: ApprovalStatus,
    pub requested_by: Id,
    pub requested_at: IsoDateTime,
    /// Owner only (server-enforced).
    pub decided_by: Option<Id>,
    pub decided_at: Option<IsoDateTime>,
    pub decision_reason: Option<String>,
}

/// Compact form for the home page ("items waiting for approval",
/// owner only).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ApprovalSummary {
    pub id: Id,
    pub target_kind: ApprovalTargetKind,
    pub target_id: Id,
    /// Human label, e.g. "Billing statement BS-2027-0001".
    pub target_label: String,
    pub requested_by: Id,
    pub requested_at: IsoDateTime,
}

/// POST /approvals/{id}/decision body.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ApprovalDecisionInput {
    pub decision: ApprovalDecision,
    pub reason: Option<String>,
}
