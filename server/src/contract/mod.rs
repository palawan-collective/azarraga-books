//! Contract types for the Azarraga Books API (milestone 1a).
//!
//! Every type here is the source of truth for `docs/API.md` and for the
//! generated TypeScript in `web/src/types/api.ts`. Wire formats follow
//! the serde attributes; the TypeScript generator respects them via
//! ts-rs' `serde-compat`.

mod approval;
mod auth;
mod billing;
mod catalog;
mod chat;
mod common;
mod customer;
mod deadline;
mod document;
mod expense;
mod forms;
mod home;
mod payment;
mod payroll;
mod quote;
mod report;
mod tax_profile;

pub use approval::*;
pub use auth::*;
pub use billing::*;
pub use catalog::*;
pub use chat::*;
pub use common::*;
pub use customer::*;
pub use deadline::*;
pub use document::*;
pub use expense::*;
pub use forms::*;
pub use home::*;
pub use payment::*;
pub use payroll::*;
pub use quote::*;
pub use report::*;
pub use tax_profile::*;
