//! Payroll runs (plan: /payroll-runs; "Approve payroll" — owner only).
//!
//! The model never calculates payroll; code computes it from confirmed
//! `rules/` data. This contract carries the shape only.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Centavos, Id, IsoDateTime};
use super::tax_profile::PayFrequency;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PayrollRunStatus {
    Draft,
    PendingApproval,
    Approved,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct PayrollRun {
    pub id: Id,
    /// e.g. "2027-01 first cutoff" — label from the pay schedule.
    pub period_label: String,
    pub pay_frequency: PayFrequency,
    pub status: PayrollRunStatus,
    pub employee_count: u32,
    /// Server-computed in centavos from confirmed rules.
    pub gross_centavos: Centavos,
    pub deductions_centavos: Centavos,
    pub net_centavos: Centavos,
    pub notes: Option<String>,
    pub created_by: Id,
    pub created_at: IsoDateTime,
    /// Owner only (server-enforced).
    pub approved_by: Option<Id>,
    pub approved_at: Option<IsoDateTime>,
}

/// POST /payroll-runs body. Computations happen server-side from
/// confirmed rules; this input only labels the run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct PayrollRunInput {
    pub period_label: String,
    pub notes: Option<String>,
}
