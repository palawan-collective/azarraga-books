//! Payments against billing statements.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Centavos, Id, IsoDateTime};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    BankTransfer,
    Check,
    Other,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Payment {
    pub id: Id,
    pub billing_statement_id: Option<Id>,
    pub customer_id: Option<Id>,
    pub amount_centavos: Centavos,
    pub method: PaymentMethod,
    pub received_at: IsoDateTime,
    /// Bank reference, check number, etc.
    pub reference: Option<String>,
    pub recorded_by: Id,
    pub notes: Option<String>,
}

/// POST /payments body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct PaymentInput {
    pub billing_statement_id: Option<Id>,
    pub customer_id: Option<Id>,
    pub amount_centavos: Centavos,
    pub method: PaymentMethod,
    pub received_at: Option<IsoDateTime>,
    pub reference: Option<String>,
    pub notes: Option<String>,
}
