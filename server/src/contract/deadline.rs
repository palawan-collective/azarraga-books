//! Deadlines (plan: home shows the next deadlines, marked confirmed or
//! unconfirmed; rules gate: every rate and deadline is dated data with
//! its source and who checked it).
//!
//! This contract carries the shape only. Actual deadlines come from
//! confirmed entries in `rules/` at runtime — nothing here invents a
//! date, and unconfirmed entries show as `unconfirmed`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Id, IsoDate, IsoDateTime};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum DeadlineStatus {
    Confirmed,
    Unconfirmed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Deadline {
    pub id: Id,
    /// Form/obligation code, e.g. `1701-C`, `2550Q` — values come from
    /// confirmed `rules/` entries, never invented here.
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub due_date: IsoDate,
    /// e.g. `2027-01`, `2027-Q1`, or null for event-based obligations.
    pub period: Option<String>,
    /// `unconfirmed` until the accountant checks it (rules gate).
    pub status: DeadlineStatus,
    /// Official issuance / source reference.
    pub source_reference: Option<String>,
    /// Who checked it (accountant), when confirmed.
    pub confirmed_by: Option<String>,
    pub confirmed_at: Option<IsoDateTime>,
}
