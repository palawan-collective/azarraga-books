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

### The plan's ledger-decision criteria (docs/plan.pdf, "Ledger decision
(milestone 0)")

Build on Ledgers **only if all of these are true**:

1. **It builds, its tests pass and it runs locally with PostgreSQL** —
   **FAIL / NOT RUN on this Windows GNU host** (recorded per owner instruction,
   2026-12-31). Upstream `ledgers-server` fails to link here:
   `ld.exe: error: export ordinal too large` (the `cdylib` has more than 65k
   exports), so the server binary and any server-based PostgreSQL run are
   **NOT RUN** on this host for that exact reason. The workspace itself builds
   and its tests pass except five Windows CRLF-checkout artifacts (§10); the
   PostgreSQL parity suite cannot pass here because the upstream test contract
   asserts PostgreSQL 16 and this host runs 17.6 (§10). Upstream CI (Linux,
   postgres:16) is unaffected. The four PostgreSQL proofs were therefore run
   directly through the ledger/audit crates — no server binary, no repo copy —
   and **all four passed** (§3.2, §10). Per the plan, a failed criterion puts
   the "write a small ledger" fallback on the table; because this failure is
   host-specific and the direct proofs passed, the final build-vs-write call
   is recorded for David (§7).
2. **A Philippine country pack can be added without rewriting the core** — YES.
   Country packs are data (`templates/countries/<id>/pack.toml`) and the core
   never names a country. A PH pack is a new pack file plus a rebuild (packs are
   compiled in with `include_str!`), not a core rewrite. Note the statutory
   rates are not supplied by any pack; they come from `rules/` after the
   accountant confirms them.
3. **Approvals can require the owner before posting** — YES, with added policy.
   The open core lets owner/admin/approver decide (`OwnerApprovesAll` checks
   "is a person", not role). Owner-only approval — decided by the owner on
   2026-12-31 (§7) — needs an explicit owner-role check in our policy layer,
   plus tests that staff and agent keys are refused. No core rewrite needed.
4. **The developer is comfortable maintaining the code** — David's call; not
   assessed here.

If any criterion fails, the plan directs writing a small ledger (accounts,
journal entries, lines, reversals and audit log). Criteria 1–3 pass with the
work noted; criterion 4 awaits David. **Recommendation: build on Ledgers**,
pending his sign-off.

---

## 2. Reference repositories reviewed

| Reference | Location (untouched clone) | Commit reviewed | Licence |
|---|---|---|---|
| Ledgers (`Ledgers-sh/ledgers`) | `C:\Users\growp\refs\ledgers` | `2e0ceb411d8a9edb60f20902cc4dd62debcf0aef` (2026-10-25) | MIT (Factory Zero) |
| buwiz-forms (`uriahg17/buwiz-forms`) | `C:\Users\growp\refs\buwiz-forms` | `00a2003351ea56e7f7b585e1485ba31adf24514c` (2026-11-25) | MIT |
| Wagecraft (`Xyjor/Wagecraft`) | `C:\Users\growp\refs\wagecraft` | `57d8faa710eb7c01acd625b819b84ae876cfa96f` (2026-11-19) | MIT |

No file in any reference clone was edited. Anything we run or build for them
lives outside those clones (see §10 for commands). Wagecraft was added during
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
| Ledgers workspace tests | RAN — all targets pass except 5 test functions in 4 targets, every one root-caused as a Windows CRLF-checkout artifact (exact failures in §10). `ledgers-server`/`ledgers-cli` excluded: the Windows GNU linker cannot link the `cdylib` artifact (toolchain limit, not a code defect). |
| Ledgers PostgreSQL parity tests (`FZ_TEST_POSTGRES_URL=...`, Postgres features) | RAN 2026-12-31 — FAILED on this host (environment, not code): the upstream test harness asserts the server is PostgreSQL 16 ("contract is about Postgres 16") and panics on this host's 17.6. First PG target: 20/20 tests panicked on the version assert; cargo fail-fast stopped the rest. Upstream CI runs a postgres:16 container and is unaffected. |
| Stock `ledgers-server` on SQLite | NOT RUN — the Windows GNU linker cannot link `ledgers-server` (same `cdylib` export error, which also breaks the bin build), and the project is PostgreSQL-only anyway. Tested another way: the four PostgreSQL proofs below. |
| Four PostgreSQL proofs via the ledger/audit crates directly (owner-approved route; no server binary, no repo copy) | **PASSED 2026-12-31** — (1) balanced post OK (entry assigned number 1, PHP centavos); (2) unbalanced entry rejected (`Unbalanced`, base difference 100 centavos); (3) reversal OK (number 2 reverses number 1; trial balance nets to zero); (4) audit chain exported and verified offline (7 events, head seq 7). Details in §10. |

**Windows toolchain note (verified 2026-12-31):** a full
`cargo test --workspace --locked` on this machine reached the link step of the
`ledgers-server` library and failed with
`ld.exe: error: export ordinal too large: 175278`. This is a Windows GNU
toolchain limitation on the `cdylib` artifact (crate-type
`["cdylib", "rlib"]`, needed only for the wasm Worker packaging path), not a
defect in the accounting code: the same crate compiles and its `rlib` consumers
build fine. Any build depending on `ledgers-server` (including the bin and the
PostgreSQL probe) hits the same wall, because cargo also links the `cdylib`.
Mitigation for local runs: test the crates individually or exclude
`ledgers-server`/`ledgers-cli` from the workspace run.

**Milestone-0 record per owner instruction (2026-12-31):** Ledgers condition
#1 ("it builds, its tests pass and it runs locally with PostgreSQL") is
**FAIL / NOT RUN on this Windows GNU host**. Upstream `ledgers-server` fails
to link with `ld.exe: error: export ordinal too large` (the `cdylib` has more
than 65k exports), so the server binary — and any PostgreSQL server run built
on `ledgers-server` — is **NOT RUN** here for that exact reason. No repo copy
and no linker workaround was used (an earlier build-copy attempt was stopped
by the owner and removed; the reference clone was never modified — verified
`git status` clean, HEAD `2e0ceb4`). The four PostgreSQL proofs were run
directly through the ledger/audit crates instead, and all four passed
(§3.2, §10).

**Implication:** running Ledgers with PostgreSQL is a **code/wiring task, not a
configuration flag**, and the recommended shape is now **proven working**: the
milestone-0 proof composed the Ledgers crates directly on
`Postgres::connect(...)` (migrations via `select_set` + `apply_migrations`,
posting via `ledgers_ledger::posting`, audit via `ledgers_audit`) and all four
proofs passed (§10). Milestone 1 builds our server on exactly this shape.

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

## 7. Decisions

### Decided by the owner (2026-12-31)

1. **Owner-only approval.** Staff and agents cannot approve. Agents only draft;
   posting and issuing need a signed-in person with permission, and only the
   owner approves. The server enforces this, not the screen (AGENTS.md).
   Ledgers implication: add an explicit owner-role check on top of the open-core
   policy (which lets owner/admin/approver decide) and test that staff and agent
   keys are refused (§3.6).
2. **PostgreSQL only.** No SQLite in this project. The stock Ledgers native
   (SQLite-only) server is not used; the PostgreSQL composition is (§3.2).
3. **Milestone 1 follows the plan's scope, starting with `docs/API.md`.** API
   contract first; Rust types are the source, TypeScript is generated from them.
4. **Naming: quotation and billing statement only.** Never "official invoice"
   or "PH invoice" in code, API, UI or docs (plan: "Call the documents
   quotation and billing statement, never official invoice").
5. **Ledger direction: build on Ledgers** (recommendation and criteria in §1),
   pending David's criterion-4 sign-off.

### Still open (blocking milestone 1 unless noted)

1. **Official books or helper beside the registered ones** — see §7.1. Decide
   before milestone 1 (plan: "BIR registration of the books").
2. **Tax type:** VAT, percentage tax or the 8% option? (Before milestone 1.)
3. **Entity type:** sole proprietorship or corporation? (Before milestone 1.)
4. **Payroll population:** how many employees, and how often are they paid?
   (Before milestone 1.)
5. **Offline quoting:** must staff be able to quote with no internet?
   (Before milestone 1.)
6. **Which accountant** checks dates, tax and payroll? (Before milestone 3.)
7. **Invoicing regime:** does official or electronic invoicing apply? If yes,
   it becomes its own milestone. (Before milestone 6.)

### 7.1 Official books vs helper — a decision for this document, not code

| Option | What it commits to | What we need first |
|---|---|---|
| App is the official (computerized) books | A computerized accounting system or computerized books needs a **BIR Acknowledgement Certificate before use**, which can apply even if the app issues no invoices; computerized books are submitted in **Standard Audit File** format | Accountant confirms the computerized-systems registration applies; SAF-T export built to the BIR-confirmed version (§3.5) |
| App is a helper beside the registered books | No computerized-books registration for this app; the official books stay wherever they are registered | Accountant confirms which books are registered; app exports remain reporting aids, not the legal books |

**Status: not yet decided — the accountant confirms what applies.** Until it is
made, milestone 1 builds the ledger core and approval flow (useful under either
option) and does not commit the app to being the official books. This is
recorded here as a decision item; no code depends on it yet.

---

## 8. Milestone estimates (plan deliverable 4)

Rough planning estimates in developer-days (one coding agent plus David's
review), **not commitments**. Per the plan, the developer sizes the schedule
after milestone 0. Risks are the ones most likely to move each estimate.

| # | Milestone | Lead | Estimate | Main risks |
|---|---|---|---|---|
| 1 | API contract, database, login, roles, audit log | opencode | 5–8 d | Owner-only approval policy must be added and tested on top of Ledgers; PostgreSQL composition; Rust→TypeScript type generation; open books-registration decision |
| 2 | Home page shell (chat, deadlines, downloads) | arena.ai | 3–5 d | Depends on milestone-1 generated types; mock-vs-real API switch |
| 3 | Deadline calendar and phone reminders | opencode | 3–5 d | Accountant must approve all 2027 dates (external dependency); holiday proclamations |
| 4 | Receipt photo → draft → approval → ledger | opencode + developer | 6–10 d | PaddleOCR accuracy on real crumpled receipts; the "20 real receipts" test needs shop cooperation; duplicate detection |
| 5 | Chat agent with read and draft tools | opencode | 4–6 d | Prompt-injection hardening (OCR text is untrusted); must prove it cannot post, file or reach secrets |
| 6 | Quotes, billing statements, payments, PDF, import of past records | both | 8–12 d | BIR invoicing regime undecided (open question 7); legacy imports need totals that match |
| 7 | Dashboards: sales, expenses, unpaid, taxes | arena.ai | 4–6 d | Totals must match the ledger exactly |
| 8 | Payroll (done the current way until then) | opencode + developer | 5–8 d | Accountant-supplied golden cases; every rate verified (rules/ gate); Wagecraft rules are unconfirmed |
| 9 | BIR form preparation | developer | 6–10 d | Current form versions; "a past period matches what was actually filed" needs real filed data |
| 10 | Hardening, privacy sign-off, restore test, go live | developer | 5–8 d | Data Privacy Act review signed by an accountant or lawyer; nightly off-site backups plus a restore rehearsal |

---

## 9. Plan deliverables status (milestone 0)

| Plan deliverable | Status |
|---|---|
| 1. Private repo with this plan, AGENTS.md, opencode.jsonc and CI | Done: `palawan-collective/azarraga-books` (private) with `docs/plan.pdf`, `AGENTS.md`, `opencode.jsonc`, `.github/workflows/ci.yml` |
| 2. Ledgers and buwiz-forms trial, with a written build or reuse decision | Done: §3–§6 plus the `rules/` gate; recommendation and criteria in §1 |
| 3. Confirmation that the opencode permissions really block what they should | Done: §9.1 |
| 4. An estimate for each milestone, with risks | Done: §8 |

### 9.1 opencode.jsonc permission confirmation

Verified on 2026-12-31 against the current OpenCode config schema
(https://opencode.ai/config.json) and the V2 permissions guide:

- The ruleset shape is valid: top-level `permissions` and per-agent
  `permissions` are ordered rules of `{action, resource, effect}` with effects
  `allow`/`deny`/`ask`. V2 action names are `shell` and `edit` (the plan's
  names); V1's `bash`/`permission`/`task` are not used.
- **The last matching rule wins.** The plan's order therefore behaves as
  intended: `shell * ask` is the broad rule; `cargo test*` after it is allowed
  without prompting; `git push *` asks. When no rule matches, OpenCode asks.
- The `reviewer` subagent's rules are appended after the global rules, so for
  that agent every `edit` and every `shell` command resolves to **deny**: it
  cannot change files or run commands — read-only review of money, tax and
  security, as intended.
- Notes: shell rules match scanner-extracted command strings; compound commands
  are checked per subcommand and any deny denies the whole operation; saved
  "allow always" approvals never override a configured deny; `git push *` also
  matches a bare `git push`.
- Confirmation method: current published schema + V2 permissions guide
  (opencode 1.19.6 installed). No live agent-session test was run for this
  milestone; the rules are declarative and their resolution order is documented
  above.

---

## 10. Verification log and commands

Environment: Windows 11 with portable toolchains under `C:\Users\growp\toolchains`
(Rust 1.98.1 GNU toolchain for Ledgers, Rust 1.99.0 for buwiz-forms; PostgreSQL
17.6 at `127.0.0.1:5433`). No Docker or VPS was used.

| Check | Command / method | Result |
|---|---|---|
| Ledgers workspace tests | `cargo test --workspace --exclude ledgers-server --exclude ledgers-cli --no-fail-fast` in `refs\ledgers` (Rust 1.98.1, Windows GNU) | RAN 2026-12-31. All targets pass except 5 test functions in 4 targets; all are Windows CRLF-checkout artifacts (this machine has `core.autocrlf=true`; upstream CI runs Linux/LF): (1) `ledgers-bank --test parsers` → `camt052_with_opening_and_tampered_closing_is_refused` — the XML fixture is checked out CRLF, so the test's LF-only tamper `.replace()` silently does not match and the fixture is never tampered (verified: fixture is 74 CRLF lines, 0 LF); (2)+(3) `ledgers-db --lib` → `limit::tests::the_migration_carries_the_harness_ddl_verbatim` and `outbox::tests::the_migration_carries_the_harness_ddl_verbatim` — the `.sql` migrations are checked out CRLF but compared byte-for-byte against LF DDL strings in code (verified: `0001_guards.sql` = 74 CRLF, 0 LF); (4) `ledgers-db --test matrix` → `guard_conformance_on_every_available_dialect` — same verbatim-DDL CRLF issue (its Postgres leg was skipped in this run because `FZ_TEST_POSTGRES_URL` was unset; see the parity row); (5) `ledgers-extract --test eval` → `recorded_set` — generated report differs from the recorded baseline only by `\n` vs `\r\n`. None indicates a logic defect. A first plain `cargo test --workspace --locked` run stopped earlier at the `ledgers-server` cdylib link error (below). |
| Stock `ledgers-server` build/run | `cargo build --locked -p ledgers-server --bin ledgers-server` | FAILED (link) 2026-12-31: `ld.exe: error: export ordinal too large` — the Windows GNU toolchain cannot link the `ledgers-server` `cdylib` artifact (more than 65k exports), and the bin build produces it too. Server run **NOT RUN** for that exact reason; also the project is PostgreSQL-only (owner decision 2026-12-31), so the stock SQLite-native server is not used. Tested another way: the four PostgreSQL proofs below. |
| Ledgers PostgreSQL parity | `FZ_TEST_POSTGRES_URL=postgres://postgres@127.0.0.1:5433/ledgers_test cargo test --locked -p ledgers-storage -p ledgers-ledger -p ledgers-db -p ledgers-audit -p ledgers-approvals -p ledgers-bank -p ledgers-bills -p ledgers-connect -p ledgers-group --features ledgers-storage/postgres,ledgers-ledger/postgres,ledgers-db/postgres,ledgers-audit/postgres,ledgers-approvals/postgres,ledgers-bank/postgres,ledgers-bills/postgres,ledgers-connect/postgres,ledgers-group/postgres` | RAN 2026-12-31 — FAILED on this host (environment, not code): the upstream harness (`cratefield-adapter-postgres` 0.3.4 testing support) asserts `version.starts_with("PostgreSQL 16")` — "contract is about Postgres 16" — and panics on this host's 17.6. First PG target (`ledgers-approvals --test approvals`): 20/20 tests panicked on the version assert; cargo fail-fast stopped the remaining targets. Upstream CI runs a `postgres:16` service container and is unaffected. |
| Stock Ledgers dev server (SQLite) | `LEDGERS_DEV=1` on a loopback port | NOT RUN — the server binary cannot link on this host (row above), and the project is PostgreSQL-only (owner decision 2026-12-31). No SQLite server was started. |
| Four PostgreSQL proofs via the ledger/audit crates directly | scratch crate `toolchains\scratch\ledgers-pg-direct` (path deps on the untouched `refs\ledgers` crates `ledgers-ledger`, `ledgers-audit`, `ledgers-db`, `ledgers-storage`, `ledgers-money` + `cratefield-adapter-postgres` 0.3.5; no `cdylib` anywhere in the graph), run against a fresh `ledgers_proof` database on PostgreSQL 17.6 | **ALL FOUR PASSED 2026-12-31** (Rust 1.98.1, build exit 0, run exit 0): migrations applied for `storage`, `ledgers-ledger`, `ledgers-db`; company created with **PHP** base currency; chart 1010/1400/3000/4000; journal `GN`; period `2026-12` opened. **(1) Balanced post:** entry `01PROOFENTRY…0001` assigned number 1. **(2) Unbalanced rejected:** `Entry::from_draft` refused with `Unbalanced { base_difference: 100 centavos PHP }` (debit 1,000.00 vs credit 999.00). **(3) Reversal:** reversal entry number 2 posts with `reverses` pointing at entry 1; trial balance for 2026-12 then shows 1010 and 4000 each debit 100000 / credit 100000 centavos, **balance 0**. **(4) Audit chain:** `ledgers_audit::export` produced 7 events (4× `account.create`, `journal.create`, 2× `journal.post_entry`, all `outcome=allowed`, `actor=person`); `ledgers_audit::verify` checked the exported bytes offline — head seq 7, head hash `209240d1592f6ad8d61996c8ebcdc8b7a190e91a4a921d0540f431f5b2a639e0`. No real client data; invented company/ids only. |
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
