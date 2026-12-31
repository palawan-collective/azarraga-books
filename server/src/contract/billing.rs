//! Billing statements (plan naming: "billing statement" — never
//! "official invoice"). A billing statement becomes official only after
//! owner approval (plan approvals table); staff cannot approve.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Centavos, Id, IsoDate, IsoDateTime};
use super::quote::{Finish, GlassThickness, GlassType};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum BillingStatus {
    Draft,
    Approved,
    Sent,
    PartiallyPaid,
    Paid,
    Voided,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct BillingLine {
    pub product_id: Option<Id>,
    pub product_name: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub quantity: u32,
    pub glass_thickness: GlassThickness,
    pub glass_type: GlassType,
    pub finish: Finish,
    pub unit_price_centavos: Centavos,
    pub line_total_centavos: Centavos,
    pub design_image_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct BillingLineInput {
    pub product_id: Option<Id>,
    pub product_name: Option<String>,
    pub width_mm: i64,
    pub height_mm: i64,
    pub quantity: u32,
    pub glass_thickness: GlassThickness,
    pub glass_type: GlassType,
    pub finish: Finish,
    pub unit_price_centavos: Centavos,
    pub design_image_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct BillingStatement {
    pub id: Id,
    /// Server-assigned, e.g. `BS-2027-0001`.
    pub number: String,
    pub customer_id: Id,
    /// Set when converted from a quotation.
    pub quote_id: Option<Id>,
    pub status: BillingStatus,
    pub lines: Vec<BillingLine>,
    pub subtotal_centavos: Centavos,
    pub tax_centavos: Centavos,
    pub total_centavos: Centavos,
    pub amount_paid_centavos: Centavos,
    pub notes: Option<String>,
    pub issued_at: Option<IsoDateTime>,
    pub due_at: Option<IsoDate>,
    pub created_by: Id,
    pub created_at: IsoDateTime,
    pub updated_at: IsoDateTime,
    /// Owner only (server-enforced).
    pub approved_by: Option<Id>,
    pub approved_at: Option<IsoDateTime>,
}

/// POST /billing body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct BillingInput {
    pub customer_id: Id,
    pub quote_id: Option<Id>,
    pub lines: Vec<BillingLineInput>,
    pub due_at: Option<IsoDate>,
    pub notes: Option<String>,
}
