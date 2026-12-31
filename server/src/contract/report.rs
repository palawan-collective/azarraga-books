//! Ledger reports (plan: /ledger/reports). Contract shape only — the
//! ledger itself is a later milestone. Totals are server-computed in
//! centavos.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Centavos, YearMonth};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct TrialBalanceRow {
    pub account_code: String,
    pub debit_centavos: Centavos,
    pub credit_centavos: Centavos,
    /// Debit positive.
    pub balance_centavos: Centavos,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct TrialBalanceReport {
    pub period: YearMonth,
    pub rows: Vec<TrialBalanceRow>,
}
