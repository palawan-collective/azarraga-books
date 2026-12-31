//! Quotations (plan naming: "quotation" — never "official invoice").
//!
//! Quote lines carry the glasswork spec: product, width, height,
//! quantity, glass 6mm/10mm, annealed/tempered, finish (dark bronze,
//! white, Analok), unit price, design image. Sizes are stored in
//! millimetres (the API also accepts metres and feet-inches at the
//! boundary in later milestones; the contract stores mm).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Centavos, Id, IsoDate, IsoDateTime};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum GlassThickness {
    #[serde(rename = "6mm")]
    Mm6,
    #[serde(rename = "10mm")]
    Mm10,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum GlassType {
    Annealed,
    Tempered,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    DarkBronze,
    White,
    Analok,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum QuoteStatus {
    Draft,
    Sent,
    Accepted,
    Declined,
    Converted,
    Voided,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct QuoteLine {
    pub product_id: Option<Id>,
    /// Snapshot of the product name at quote time.
    pub product_name: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub quantity: u32,
    pub glass_thickness: GlassThickness,
    pub glass_type: GlassType,
    pub finish: Finish,
    /// Staff-entered unit price in centavos.
    pub unit_price_centavos: Centavos,
    /// Server-computed: unit_price_centavos * quantity.
    pub line_total_centavos: Centavos,
    pub design_image_url: Option<String>,
    pub notes: Option<String>,
}

/// POST /quotes line input. `product_name` is optional: taken from the
/// product when `product_id` is set, otherwise typed by staff.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct QuoteLineInput {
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
pub struct Quote {
    pub id: Id,
    /// Server-assigned, e.g. `Q-2027-0001`.
    pub number: String,
    pub customer_id: Id,
    pub status: QuoteStatus,
    pub lines: Vec<QuoteLine>,
    /// Server-computed totals in centavos.
    pub subtotal_centavos: Centavos,
    pub tax_centavos: Centavos,
    pub total_centavos: Centavos,
    pub notes: Option<String>,
    pub valid_until: Option<IsoDate>,
    pub created_by: Id,
    pub created_at: IsoDateTime,
    pub updated_at: IsoDateTime,
    pub sent_at: Option<IsoDateTime>,
}

/// POST /quotes body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct QuoteInput {
    pub customer_id: Id,
    pub lines: Vec<QuoteLineInput>,
    pub notes: Option<String>,
    pub valid_until: Option<IsoDate>,
}
