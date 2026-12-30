# Azarraga Glass and Aluminum — Bookkeeping Backend Decisions

**Milestone:** 0 (reference review and technical assessment only)  
**Date:** 2026-12-31  
**Status:** awaiting owner approval — no application code has been written

This project is a new, private BIR/bookkeeping web app for Azarraga Glass and
Aluminum. Stack requirements: Rust, Axum, SQLite/PostgreSQL persistence,
Python/PaddleOCR for receipts, and a future frontend built by arena.ai. Money is
stored as `i64` centavos, journals must balance, agents may only draft, the
owner approves, and **no rate, deadline, or price may be invented**.

---

## 1. Recommendation in one page

**Recommended: use Ledgers as the accounting core library, wrapped in our own
thin Axum/PostgreSQL service and a Philippine compliance layer. Do not ship the
unmodified `ledgers-server` binary and do not write a ledger from scratch.**

Why this is the right base:

- It already provides a real double-entry ledger, balanced journal posting,
  reversals, period close, chart of accounts, parties/subledgers, bank
  statements, documents, reports, agent keys with spending limits, an approval
  queue, and an append-only hash-chained audit log under the MIT licence.
- Money is integer-based, and PHP is already a supported ISO 4217 currency
  (`PHP`, minor unit 2).
- The gaps are in the **Philippine layer, billing surface, and deployment
  wiring** — areas we must build for this business anyway. They are not gaps in
  the double-entry engine.

What we must build or decide ourselves, regardless of base:

1. A PostgreSQL server composition (Ledgers' stock native server is
   SQLite-only in code; see §3.2).
2. Philippines tax/registration setup, BIR invoice/receipt layout, and BIR
   books/reports.
3. A BIR SAF-T export layer (not present in Ledgers; see §3.5).
4. Billing features beyond one-off invoices and credit notes.
5. Stricter owner-only approval rules if the owner wants only the owner to
   approve (Ledgers open core lets any signed-in person with an approver role
   decide; see §3.4).
6. A reviewed rules register with accountant sign-off (started in
   [`rules/`](../rules/README.md)).

Writing a small ledger from scratch is only preferable if strict owner-only
approval and a PH-first data model are worth re-implementing journal,
subledger, period, agent-policy, and audit-chain machinery. Given the need to
ship quickly with a defensible audit trail, **Ledgers core + our wrapper is the
lower-risk choice**.

---

## 2. Reference repositories reviewed

| Reference | Location (untouched clone) | Commit reviewed | Licence |
|---|---|---|---|
| Ledgers (`Ledgers-sh/ledgers`) | `C:\Users\growp\refs\ledgers` | `2e0ceb411d8a9edb60f20902cc4dd62debcf0aef` (2026-10-25) | MIT (Factory Zero) |
| buwiz-forms (`uriahg17/buwiz-forms`) | `C:\Users\growp\refs\buwiz-forms` | `00a2003351ea56e7f7b585e1485ba31adf24514c` (2026-11-25) | MIT |
| Wagecraft (`Xyjor/Wagecraft`) | `C:\Users\growp\refs\wagecraft` | `57d8faa710eb7c01acd625b819b84ae876cfa96f` (2026-11-19) | MIT |

No file in any reference clone was edited. Anything we run or build for them
lives outside those clones (see §8 for commands). Wagecraft was added during
milestone 0 because the owner asked that any outdated or unverified Wagecraft
rule be captured as unconfirmed as well.

---

## 3. Ledgers assessment

### 3.1 What works in our favour

- **Stack:** Rust workspace, edition 2024, pinned toolchain 1.98.1, 25 crates.
  The server is axum-based; storage is abstracted behind the Cratefield
  `Database` port.
- **Accounting core:** double-entry journal commands, balanced-entry checks,
  reversals, fiscal years/periods, chart of accounts, parties, subledgers,
  bank import/reconciliation, documents, trial balance, P&L, and balance sheet.
  The command registry covers roughly 100 commands across accounts, parties,
  entries, invoices, bills, bank, documents, policy, approvals, and reports.
- **Money:** integer minor units; `ledgers-money` recognises PHP (test vector:
  `PHP 608 2 active`).
- **Audit trail:** strong, see §3.5.
- **Licence:** MIT; no copyleft obligation on our backend.

### 3.2 PostgreSQL status

**Stock native server is SQLite-only in code.** `crates/ledgers-server/src/native.rs`
hardcodes `SqliteDatabase::open(...)` and applies `module.migrations().sqlite`.
`DATABASE_PATH` only selects a SQLite file; there is no PostgreSQL switch in the
server binary or its Cargo features.

**The lower layers are PostgreSQL-capable.** The storage/database crates carry
PostgreSQL parity tests driven by `FZ_TEST_POSTGRES_URL`; CI runs a separate
Postgres job for `ledgers-storage`, `ledgers-ledger`, `ledgers-db`,
`ledgers-audit`, `ledgers-approvals`, `ledgers-bank`, `ledgers-bills`,
`ledgers-connect`, and `ledgers-group`. The compatible adapter
`cratefield-adapter-postgres` 0.3.5 (MIT, same `cratefield-core 0.10` line) is
published, and `Native::db_arc` accepts any `Database`.

**Milestone-0 test results (this machine, PostgreSQL 17.6 on 127.0.0.1:5433):**

| Check | Result |
|---|---|
| Ledgers workspace tests (`cargo test --workspace --locked`) | {{LEDGERS_WORKSPACE_TESTS}} |
| Ledgers PostgreSQL parity tests (`FZ_TEST_POSTGRES_URL=...`, Postgres features) | {{LEDGERS_PG_PARITY}} |
| Stock `ledgers-server` on SQLite | {{LEDGERS_SQLITE_SERVER}} |
| PostgreSQL probe server (stock composition with `cratefield-adapter-postgres`) | {{LEDGERS_PG_PROBE}} |

**Windows toolchain note (verified 2026-12-31):** a full
`cargo test --workspace --locked` on this machine reached the link step of the
`ledgers-server` library and failed with
`ld.exe: error: export ordinal too large: 175278`. This is a Windows GNU
toolchain limitation on the `cdylib` artifact (crate-type
`["cdylib", "rlib"]`, needed only for the wasm Worker), not a defect in the
accounting code: the same crate compiles and its `rlib` consumers build fine.
Mitigation for local runs: test the crates individually or exclude
`ledgers-server`/`ledgers-cli` from the workspace run; the server's own tests
were run separately (see §8).

**Implication:** running Ledgers with PostgreSQL is a **code/wiring task, not a
configuration flag**. The recommended shape is a small server crate of ours
that composes the Ledgers crates on `Postgres::connect(...)` with
`apply_harness_migrations`, or a reviewed patch/fork of `native.rs` if we want
to keep the stock server. That work must be scheduled after approval.

### 3.3 Philippines (PH) and BIR setup gaps

- **No Philippines country pack.** `templates/countries/` contains `au`, `de`,
  `eu`, `gb`, `generic`, `id`, `nl`, `sg`, `us`. Packs are compiled into the
  binary with `include_str!`; core code never names a country. A PH pack would
  be a new code change, not a settings file drop-in.
- **Generic pack gives no statutory numbers.** It sets `user_rates = true`,
  supplies no tax rates or thresholds, and sets `registration.validator = "any"`
  with the note that Ledgers does not check the format for that country. It is
  a blank canvas, not PH compliance.
- **No BIR forms, BIR books, or BIR tax rules.** No BIR/Philippines references
  exist beyond the PHP currency entry. BIR form calculations (e.g. 2550Q,
  2551Q, 1701Q/1701A, withholding) and BIR deadline tables are absent.
- **PHP is supported as a currency**, so the ledger can hold PHP amounts in
  centavos. That is the only PH-specific capability confirmed.

### 3.4 Billing and invoicing gaps

The open-core invoice crate is narrow:

- Registered commands: only **`invoices.issue`** and **`invoices.credit`**.
- Invoice inputs: `customer_id`, `series`, `issue_date`, `supply_date`,
  `payment_terms_days` (defaults to customer terms, then 14 days), `currency`,
  `rate`, and lines. There are no BIR-required fields such as TIN, business
  style, registered business name/address, or authority details confirmed in
  the model.
- Numbering is simply `{series}-{fiscal_year}-{number:04}`.
- The HTML invoice template carries German/EU wording, including an
  `UStG`-oriented test and intra-EU/reverse-charge notices; e-invoice XML covers
  XRechnung 3.0 (UBL/CII) and Factur-X only.
- Missing flows confirmed by code/registry review: recurring invoices,
  estimates/quotes, dunning/reminders, customer statements, standalone official
  receipt or collection receipt issuance, and a BIR sales book/CR journal.
- Accounts-receivable cash application exists mostly through bank transactions
  and open-item matching; `bill.pay` is money-out only.

**Implication:** BIR-style invoicing, official receipts, and PH books must be
specified with the accountant and built as our layer. Ledgers' invoice core
can still seed journal entries, but we should not expose its invoice UI/template
as-is.

### 3.5 BIR SAF-T export and audit trail — direct answer

**Can the chosen ledger export BIR Standard Audit File data? No, not today.**

- No BIR SAF-T (Standard Audit File–Tax) export exists in the Ledgers code we
  reviewed. There is no `ledgers-export` crate; `docs/PLAN.md` lists
  "`ledgers-export` — Full export and import (open format), **later SAF-T**" as
  a planned crate. No SAF-T schema, BIR SAF-T XML writer, or BIR-specific
  validation is present.
- Operational reports exposed by the server are JSON API responses
  (`reports.trial_balance`, `reports.profit_and_loss`,
  `reports.balance_sheet`, and other report commands), not regulatory file
  exports. There is no CSV/XML SAF-T download in the registry or server routes.
- **Conclusion:** SAF-T is a gap we must scope and build (or have built) from
  the accountant-supplied BIR SAF-T version and validation rules. It is not a
  reason to reject Ledgers as the journal core, but it must be an explicit work
  item.

**Can it keep a full audit trail? Yes — the strongest part of Ledgers for this
use case.**

- Every command writes an `AuditEvent` inside the **same database batch** as the
  action. A rolled-back posting leaves no false audit claim. Events record
  actor (person or agent key/tier), command, SHA-256 of canonical input,
  outcome, reason, objects touched, approval id, and request id.
- Events form a per-company **SHA-256 hash chain** over canonical JSON
  (`prev_hash` + event), with gapless `seq`, a database primary key blocking
  forks, and append-only triggers that reject `UPDATE` and `DELETE` in both
  SQLite and PostgreSQL.
- Anchors (default every 100 events, or on demand) publish the chain head to
  an outbox so a deleted tail is detectable.
- `ledgers-audit` provides full-chain JSON Lines export (`export`), an offline
  verifier (`verify`), and a standalone CLI (`ledgers-audit verify <file|->`,
  exit 0 intact / 1 broken / 2 usage error).
- **Caveats to plan around:** `audit.export` is not a registered server/CLI
  command; the full-chain JSONL export is currently a library function, so our
  wrapper must expose it. The server exposes only `audit.list` (paged, filtered,
  human-only). The audit log stores the input **hash**, not the full input
  payload; source documents and visible business records live in their own
  tables/documents module. This is a strong system audit trail, not a BIR SAF-T
  or BIR audit file.

### 3.6 Agent, approval, and owner-control fit

- **Agent keys:** company-owned, created/revoked by owner or admin, with tiers
  `read`, `draft`, and `post-within-limits`, per-currency per-entry and rolling
  daily limits. This matches "agent drafts" well.
- **Approval gate:** `approvals.decide` is restricted by the role matrix to
  `owner`, `admin`, or `approver`. The open-core policy is
  `OwnerApprovesAll`, but its implementation checks "is a person" (`is_owner()`),
  not "has the owner role". So an admin or approver can decide as well. If the
  owner wants **only the owner** to approve, we need an additional policy check.
- **Segregation of duties:** a person cannot approve a request raised by their
  own agent key; another approver can. Rejection needs no fresh sign-in; bulk
  approval is limited to low-risk requests in one currency.
- **Risk and step-up:** high-risk requests require sign-in within 300 seconds
  (`FRESH_SIGN_IN_SECS`). The passkey/WebAuthn code path exists in the crate,
  but the native server wires `NoCredentialKeys` and does not support passkey
  assertions.
- **Configurable in open core:** only `approval_settings.low_risk_limits` and
  `request_ttl_hours` (default 24 hours). Approval chains, thresholds per role,
  and custom SoD beyond the own-key rule are hosted-service features, not open
  core.

**Implication:** base agent/approval behaviour is usable and well tested, but
owner-only approval and any richer escalation must be specified by the owner
and implemented/tested by us.

---

## 4. buwiz-forms assessment — usable without its desktop app?

**Short answer: the rule-evaluation core and tax-calendar engine are
technically usable headlessly, but the rules themselves are not production-ready
and must not drive real deadlines or returns.**

### 4.1 Technical independence confirmed

- `bir-rules` is a pure Rust library (JSON, big integers, SHA-256; no GPUI,
  database, or network). Its test suite passes: **124 passed, 0 failed**
  (`cargo test -p bir-rules --locked`).
- The tax calendar lives in `bir-core::calendar_rules` and
  `bir-core::official_holidays`. It depends on `chrono`/`serde`/`serde_json`,
  not GPUI. A standalone probe compiling those two source files with only a
  minimal `FormDraftSummary` stub (needed because those modules reference
  `crate::forms`) ran **30 tests, all passing, in 0.18 s**.
- So the calendar logic and data can run in a backend service or CLI without
  the desktop UI.
- A separate headless `bir` CLI exists, but it is a token-protected agent host
  for the desktop database, and the app documentation says queue submission is
  refused; it is not needed to reuse the rules crate.

### 4.2 Why the rules are still not usable for production

- **Reviewed rule registry is empty.** `bir-rules`' generated registry has zero
  reviewed rule sets. The only generated candidate is 2550Q v2024, compiled
  under `#[cfg(test)]` only.
- **Forms corpus is not runtime-loaded.** `rules/forms/` has 43 form
  directories and 43 manifests whose extraction status is `complete`, but the
  project's own `docs/FORMS.md` says **0 forms are `release_ready`** and all 43
  report `ScaffoldOnly` (missing parity gates). The JSON corpus is research
  evidence, not executable/validated production rules.
- **Tax calendar is compiled-in static data.** Base recurring deadlines are
  Rust constants inside `calendar_rules.rs`, with code comments citing corpus
  paths (e.g. `rules/forms/.../workflow.json`), not verified legal citations.
  The file header states the tests pin what the code does, not independent legal
  verification.
- **Holiday table is incomplete and undated.** `official_holidays.rs` contains
  only `HOLIDAYS_2026`: ten regular holidays, **no proclamation number**, no
  special non-working days, no Eid'l Fitr or Eid'l Adha, and no 2027 table.
  Weekend-only adjustment applies in years without a table. Deadline movement
  therefore misses holidays and is not reliable for real filings.
- **Version currency is unverified.** 2550Q references package 7.9.6.0 while
  the app covers eBIRForms 7.9.6.2.1, and there is no evidence the rules match
  current BIR issuances.

**Implication:** use buwiz-forms as a reference for domain structure and
evidence links only. Every rule candidate has been recorded as unconfirmed in
[`rules/unconfirmed.json`](../rules/unconfirmed.json) and blocked from use
until the accountant supplies and checks it.

---

## 5. Wagecraft assessment

Wagecraft is a Rust/Tauri desktop HR and payroll training project for small
Philippine businesses. It was inspected, not executed.

- **Self-declared training status.** Its plan says it is a training project and
  that "every rate and table must be verified against the official SSS,
  PhilHealth, Pag-IBIG, BIR, and DOLE issuances before the software is used to
  pay real people." It also states v1 does not compute 13th-month pay
  (PD 851) — a known gap.
- **Dated rule pack.** Migration `0009_rule_packs.sql` seeds a `PH-2026` pack
  effective 2026-01-01 covering SSS brackets, PhilHealth rates/floor/ceiling,
  Pag-IBIG rates/base, BIR withholding tax on compensation, and DOLE premium
  pay multipliers. The seed comment says: "Verify against the agencies'
  issuances before real use."
- **Weak provenance.** Its plan Appendix A (compiled 2026-10-02) says to verify
  every value. The consulted list is mostly news and vendor blogs (PIA,
  KAMI Workforce, Sprout, Timekeep, SweldoPH) with official sites listed as
  "references to check", not as confirmed citations for each figure.
- **Holiday data is demo-only.** `src-tauri/src/seed.rs` carries a 2026
  holiday list for the demo database; the code comment says HR must enter the
  real list from each year's proclamation.

**Implication:** do not copy any Wagecraft rate, bracket, multiplier, or
holiday into production. Its rule families are recorded as unconfirmed in
[`rules/unconfirmed.json`](../rules/unconfirmed.json).

---

## 6. Rules gate and next step on rules

- Register: [`rules/README.md`](../rules/README.md) and
  [`rules/unconfirmed.json`](../rules/unconfirmed.json).
- 10 grouped rule entries are recorded from buwiz-forms (4) and Wagecraft (6),
  all with `status: "unconfirmed"`, `usable: false`,
  `verified_by_accountant: false`, plus a known-gap note for 13th-month pay.
- The app must not embed these rules. When the accountant supplies official
  issuances and effectivity dates, an entry can be promoted to `confirmed` with
  source and sign-off fields filled. Only then is implementation scheduled.

---

## 7. Decisions requested from the owner

1. **Approve the ledger direction:** Ledgers as the accounting core library
   under our own Axum/PostgreSQL service, or direct us to write a small ledger
   ourselves. Recommendation: **Ledgers core**.
2. **Approve the PostgreSQL approach:** thin server composition/port on
   `cratefield-adapter-postgres` (with tests) rather than the stock SQLite-only
   native binary. If we must keep Ledgers pristine as a dependency, the wrapper
   service is the cleaner path.
3. **Owner-only approval:** must only the owner be able to approve, or may an
   admin/approver also decide? If only the owner, we will add and test that
   policy.
4. **Accountant engagement:** ask the accountant to confirm, with official
   sources and effectivity, (a) Azarraga's tax types/forms and filing
   deadlines, (b) holiday proclamations, (c) BIR invoice/receipt and books
   requirements, (d) the required BIR SAF-T version/fields, and (e) the payroll
   rules in `rules/unconfirmed.json` if payroll is in scope.
5. **Milestone 1 scope:** after approval, implement the smallest end-to-end
   slice: PostgreSQL-backed service, company setup, chart of accounts, journal
   posting + reversal, owner login/approval, audit export, and one PH invoice
   draft — with no unconfirmed rates or deadlines in code.

---

## 8. Verification log and commands

Environment: Windows 11 with portable toolchains under `C:\Users\growp\toolchains`
(Rust 1.98.1 GNU toolchain for Ledgers, Rust 1.99.0 for buwiz-forms; PostgreSQL
17.6 at `127.0.0.1:5433`). No Docker or VPS was used.

| Check | Command / method | Result |
|---|---|---|
| Ledgers workspace tests | `cargo test --workspace --locked` in `refs\ledgers` | {{LEDGERS_WORKSPACE_TESTS}} |
| Ledgers PostgreSQL parity | `FZ_TEST_POSTGRES_URL=postgres://postgres@127.0.0.1:5433/ledgers_test cargo test --locked -p ledgers-storage -p ledgers-ledger -p ledgers-db -p ledgers-audit -p ledgers-approvals -p ledgers-bank -p ledgers-bills -p ledgers-connect -p ledgers-group --features ledgers-storage/postgres,ledgers-ledger/postgres,ledgers-db/postgres,ledgers-audit/postgres,ledgers-approvals/postgres,ledgers-bank/postgres,ledgers-bills/postgres,ledgers-connect/postgres,ledgers-group/postgres` | {{LEDGERS_PG_PARITY}} |
| Stock Ledgers dev server | `LEDGERS_DEV=1` on a loopback port | {{LEDGERS_SQLITE_SERVER}} |
| Ledgers PostgreSQL probe | external probe crate `toolchains\scratch\ledgers-pg-server` using `cratefield-adapter-postgres` 0.3.5 + stock composition, loopback only | {{LEDGERS_PG_PROBE}} |
| buwiz `bir-rules` | `cargo test -p bir-rules --locked` | **124 passed, 0 failed** |
| buwiz headless calendar probe | copied `calendar_rules.rs` + `official_holidays.rs` into `toolchains\scratch\bir-calendar-headless` with a minimal `FormDraftSummary` stub; `cargo test` | **30 passed, 0 failed** |
| Wagecraft | source/doc review only; no execution | training project; all rules unconfirmed |

No claim above is based on a repository README feature list alone where the
corresponding code could be checked.

### Key files inspected

- Ledgers: `crates/ledgers-server/src/native.rs`, `crates/ledgers-server/Cargo.toml`,
  `crates/ledgers-server/src/dispatch/approvals.rs`,
  `crates/ledgers-approvals/src/rules.rs`, `docs/permissions.md`,
  the crate table in `docs/PLAN.md`, `docs/audit-format.md`,
  `crates/ledgers-audit/src/{lib,chain,verify}.rs`,
  `crates/ledgers-invoice/src/{model,commands,template,einvoice}.rs`,
  `templates/countries/*/pack.toml`, `crates/ledgers-tax/src/country.rs`,
  `crates/ledgers-money/src/currency.rs`, `crates/ledgers-commands/src/registry.rs`,
  `.github/workflows/ci.yml`.
- buwiz-forms: `crates/bir-core/src/{calendar_rules,official_holidays,calendar_ics}.rs`,
  `crates/bir-core/Cargo.toml`, `crates/bir-rules/src/{lib,generated/*}.rs`,
  `crates/bir-rules/src/generated/registry.rs`, `docs/FORMS.md`, `README.md`,
  `rules/forms/*/manifest.json`, `rules/ir/v2/`, `docs/agent.md`.
- Wagecraft: `README.md`, `PRODUCT.md`, `docs/wagecraft-plan.md`,
  `src-tauri/migrations/0009_rule_packs.sql`,
  `src-tauri/migrations/0014_minimum_wage_earner.sql`,
  `src-tauri/src/domain/payroll/rules.rs`, `src-tauri/src/seed.rs`.
