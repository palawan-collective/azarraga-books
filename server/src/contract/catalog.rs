//! Catalog products: category > type > series, images (plan modules).
//! Staff enter prices; the app never invents a price or formula.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Centavos, Id, IsoDateTime};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Product {
    pub id: Id,
    /// e.g. "windows", "doors", "sliding"
    pub category: String,
    /// e.g. "casement", "swinging"
    pub product_type: String,
    /// e.g. "AW-1000"
    pub series: String,
    pub name: String,
    pub description: Option<String>,
    pub images: Vec<String>,
    /// Base unit price in centavos, when the product carries one.
    /// Staff-entered; may be null for made-to-measure pricing.
    pub base_unit_price_centavos: Option<Centavos>,
    pub active: bool,
    pub created_at: IsoDateTime,
    pub updated_at: IsoDateTime,
}

/// POST /catalog and PATCH /catalog/{id} body.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct ProductInput {
    pub category: String,
    pub product_type: String,
    pub series: String,
    pub name: String,
    pub description: Option<String>,
    pub images: Vec<String>,
    pub base_unit_price_centavos: Option<Centavos>,
    pub active: bool,
}
