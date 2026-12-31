//! Business tax profile — parameterized per the plan's open questions
//! (VAT vs percentage vs 8%; sole prop vs corporation; employee count
//! and pay frequency; offline quoting).
//!
//! Owner-managed: staff cannot manage rates (plan approvals table).
//! Values are entered by the owner/accountant; the app never invents a
//! regime, rate or threshold.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Id, IsoDateTime};

/// VAT, percentage tax, or the 8% option.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TaxRegime {
    Vat,
    Percentage,
    EightPercent,
}

/// Sole proprietorship or corporation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    SoleProp,
    Corporation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PayFrequency {
    Weekly,
    SemiMonthly,
    Monthly,
}

/// The shop's business tax profile (GET /tax-profile).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct TaxProfile {
    pub id: Id,
    pub entity_type: EntityType,
    pub tax_regime: TaxRegime,
    pub employee_count: u32,
    pub pay_frequency: PayFrequency,
    /// Staff must be able to quote with no internet (plan open question).
    pub offline_quote_required: bool,
    pub legal_name: String,
    pub trade_name: Option<String>,
    pub address: Option<String>,
    /// TIN: encrypted at rest, keys outside the repo, access logged (plan
    /// security). Masked in list responses; never logged.
    pub tin: Option<String>,
    /// Revenue District Office code (BIR).
    pub rdo_code: Option<String>,
    pub email: Option<String>,
    pub contact_number: Option<String>,
    pub updated_at: IsoDateTime,
}

/// PUT /tax-profile body (owner only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct TaxProfileInput {
    pub entity_type: EntityType,
    pub tax_regime: TaxRegime,
    pub employee_count: u32,
    pub pay_frequency: PayFrequency,
    pub offline_quote_required: bool,
    pub legal_name: String,
    pub trade_name: Option<String>,
    pub address: Option<String>,
    pub tin: Option<String>,
    pub rdo_code: Option<String>,
    pub email: Option<String>,
    pub contact_number: Option<String>,
}
