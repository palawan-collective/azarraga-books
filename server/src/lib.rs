#![forbid(unsafe_code)]
//! # azarraga-server — API contract (milestone 1a)
//!
//! The Rust contract types in [`contract`] are the single source of truth
//! for the API. TypeScript types are generated from them into
//! `web/src/types/api.ts`:
//!
//! ```sh
//! cargo run -p azarraga-server --bin gen_types
//! ```
//!
//! Rules (AGENTS.md, docs/plan.pdf):
//!
//! - Money is whole centavos (`i64`). Never floating point.
//! - Dates are ISO-8601 strings (`YYYY-MM-DD`; RFC 3339 UTC datetimes).
//! - Documents are `quotation` and `billing_statement` only — never
//!   "official invoice".
//! - The tax profile is parameterized: regime (VAT | percentage | 8%),
//!   entity type (sole prop | corporation), employee count, pay
//!   frequency, offline-quoting requirement.
//! - Rates, deadlines and form rules are dated data with source and
//!   checker; unchecked entries show as unconfirmed. Nothing here invents
//!   a rate, deadline or price.
//! - No database, auth implementation or ledger in this milestone:
//!   contract types only.
//!
//! No real client data, TINs, keys or receipts appear here or in tests.

pub mod contract;
