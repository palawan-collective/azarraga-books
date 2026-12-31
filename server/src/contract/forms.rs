//! BIR form preparation (plan: /forms; milestone 9). Contract shape
//! only.
//!
//! Form applicability depends on the tax profile; form values come from
//! confirmed `rules/` entries and posted records at runtime. Nothing
//! here invents a form, rate or deadline — unconfirmed entries show as
//! `unconfirmed` (rules gate).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Id, IsoDateTime, YearMonth};
use super::deadline::DeadlineStatus;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct FormSummary {
    /// e.g. `2550Q`, `1701-C` — from confirmed rules only.
    pub code: String,
    pub title: String,
    /// Whether this form applies to the current tax profile.
    pub applicable: bool,
    /// `unconfirmed` until the accountant checks it (rules gate).
    pub status: DeadlineStatus,
}

/// GET /forms/{code}/preview response. Prepared field values are added
/// in milestone 9 from confirmed rules and posted records; the preview
/// is never filed by the app (a person files and pays).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct FormPreview {
    pub id: Id,
    pub code: String,
    pub period: YearMonth,
    pub status: DeadlineStatus,
    pub prepared_at: Option<IsoDateTime>,
    /// e.g. "Not confirmed by the accountant yet — values withheld."
    pub note: Option<String>,
}
