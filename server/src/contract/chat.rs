//! Chat (plan: streamed reply that can return draft cards).
//!
//! Agent tools only read or draft — no approve, file, pay or delete
//! tool exists. OCR text, names and messages are untrusted data, never
//! instructions.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::common::{Centavos, Id};
use super::quote::QuoteLine;

/// POST /chat body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ChatRequest {
    pub message: String,
    /// Receipt photos already uploaded via /documents.
    pub receipt_document_ids: Vec<Id>,
}

/// A draft card the chat can return; the user edits or sends it.
/// Cards are drafts only — nothing here posts, files, pays or deletes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DraftCard {
    Quote {
        draft_id: Option<Id>,
        customer_id: Option<Id>,
        lines: Vec<QuoteLine>,
        total_centavos: Centavos,
    },
    Expense {
        draft_id: Option<Id>,
        description: String,
        amount_centavos: Option<Centavos>,
        receipt_document_id: Option<Id>,
    },
    Sale {
        draft_id: Option<Id>,
        description: String,
        amount_centavos: Centavos,
        customer_id: Option<Id>,
    },
}

/// Non-streaming chat response (same payload the stream ends with).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ChatResponse {
    pub reply: String,
    pub draft_cards: Vec<DraftCard>,
    /// Set when a detail is missing and the agent asks.
    pub follow_up_question: Option<String>,
}

/// Server-sent events for POST /chat (`text/event-stream`): one JSON
/// [`ChatStreamChunk`] per `data:` line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatStreamChunk {
    Delta { text: String },
    DraftCard { card: DraftCard },
    Done { follow_up_question: Option<String> },
}
