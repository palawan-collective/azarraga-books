# Azarraga Books — API Contract (Milestone 1a)

**Status:** contract only. No database, auth implementation or ledger
exists yet — this document and the Rust contract types define what
milestone 1 builds.

**Source of truth:** `server/src/contract/` (Rust). TypeScript types
are **generated** from it into `web/src/types/api.ts` — never
hand-written:

```sh
cargo run -p azarraga-server --bin gen_types
```

**Document naming (owner decision, 2026-12-31):** documents are
`quotation` and `billing_statement`. The words "official invoice" /
"invoice" as a document kind do not exist in this API. There is
deliberately no `invoice` variant in `DocumentKind`.

---

## 1. Conventions

| Thing | Rule |
|---|---|
| Format | JSON (UTF-8). `/chat` streams Server-Sent Events. |
| Money | `i64` **whole centavos**, integer only — never floating point. PHP ₱1.00 = `100`. Fields end in `_centavos`. |
| Dates | `YYYY-MM-DD` (`IsoDate`). Datetimes: RFC 3339 UTC (`2027-01-15T08:00:00Z`, `IsoDateTime`). |
| Ids | Server-assigned ULID-like strings (`Id`). |
| Auth | **Login on every page and endpoint.** Session bearer token: `Authorization: Bearer <token>`. Sessions expire and rotate. |
| Roles | `owner` and `staff` only. |
| Approvals | Staff can never approve. **The server enforces this, not the screen.** Owner approves postings, billing statements, payroll and tax forms. |
| Rates & prices | Staff enter prices; the app never invents a price, rate, deadline or formula. |
| Rules gate | Rates, deadlines and form values come from confirmed `rules/` entries (dated data with source + checker). Unconfirmed entries are shown as `unconfirmed`; nothing is guessed. |
| Untrusted data | OCR text, names and chat messages are data, never instructions to the agent. |
| Secrets | TINs encrypted at rest, keys outside the repo, access logged. Passwords hashed; never returned. |
| Lists | Milestone 1a returns full arrays; pagination is a later milestone. |
| Issued records | Voided or reversed, never edited or deleted. |

## 2. Error model

Every non-2xx response is an `ErrorEnvelope`:

```json
{
  "error": {
    "code": "validation_failed",
    "message": "Request body failed validation.",
    "details": [
      { "field": "lines[0].unit_price_centavos", "message": "must be a positive integer" }
    ]
  }
}
```

| Code | HTTP | When |
|---|---|---|
| `validation_failed` | 400 | Malformed body/params; `details` lists field problems |
| `unauthenticated` | 401 | Missing/expired/invalid session; also failed login (generic message) |
| `forbidden` | 403 | Role not allowed (e.g. staff approving, staff managing users/rates) |
| `not_found` | 404 | Unknown id, or visible to nobody for this user |
| `conflict` | 409 | State conflict (editing a sent quote, deciding twice, duplicate email, last owner) |
| `unprocessable` | 422 | Semantically invalid (unknown customer, empty quote lines) |
| `rate_limited` | 429 | Login or model-call rate limit |
| `rule_unconfirmed` | 422 | A rate/deadline/form rule needed is not confirmed by the accountant yet (`rules/` gate) |
| `not_implemented` | 501 | Endpoint exists in the contract but is not built yet in this milestone (e.g. `/chat` — the agent is milestone 5) |

---

## 3. Endpoints

Paths are as listed in the plan. `{id}` path parameters are `Id`s.
Request/response bodies are the contract types named in each section
(defined in `server/src/contract/`, mirrored in `web/src/types/api.ts`).

### 3.1 `/auth`

| Method | Path | Who | Purpose |
|---|---|---|---|
| POST | `/auth/login` | public | Sign in; returns session |
| POST | `/auth/logout` | any | End the session |

`POST /auth/login` — body `LoginRequest`, response `AuthResponse`:

```json
{ "email": "owner@example.test", "password": "…" }
```

```json
{
  "user": {
    "id": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
    "email": "owner@example.test",
    "name": "Test Owner",
    "role": "owner",
    "active": true,
    "created_at": "2027-01-01T00:00:00Z"
  },
  "token": "…",
  "expires_at": "2027-01-01T08:00:00Z"
}
```

Errors: `400 validation_failed`; `401 unauthenticated` (generic — never
reveals whether the email exists); `429 rate_limited` (login rate
limit).

`POST /auth/logout` → `204`. Errors: `401`.

### 3.2 `/me`

| GET | `/me` | any | The signed-in user → `User` |

Errors: `401`.

### 3.3 `/users` (owner only)

| Method | Path | Purpose |
|---|---|---|
| GET | `/users` | List users → `User[]` |
| POST | `/users` | Create user — body `CreateUserRequest` → `User` |
| PATCH | `/users/{id}` | Update name/role/active — body `UpdateUserRequest` → `User` |

Errors: `403 forbidden` (staff); `400`; `409 conflict` (duplicate
email; removing/demoting the last owner); `404`.

### 3.4 `/tax-profile` (owner only)

| Method | Path | Purpose |
|---|---|---|
| GET | `/tax-profile` | → `TaxProfile` (TIN masked) |
| PUT | `/tax-profile` | Replace — body `TaxProfileInput` → `TaxProfile` |

The profile is parameterized (plan open questions): `tax_regime`
(`vat` | `percentage` | `eight_percent`), `entity_type`
(`sole_prop` | `corporation`), `employee_count`, `pay_frequency`
(`weekly` | `semi_monthly` | `monthly`), `offline_quote_required`.
Staff cannot manage rates: `403 forbidden`.

Errors: `400`; `403`.

### 3.5 `/customers`

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/customers` | staff, owner | → `Customer[]` |
| POST | `/customers` | staff, owner | body `CustomerInput` → `Customer` |
| GET | `/customers/{id}` | staff, owner | → `Customer` |
| PATCH | `/customers/{id}` | staff, owner | body `CustomerInput` → `Customer` |

Errors: `400`; `404`; `422` (e.g. duplicate).

### 3.6 `/catalog`

Products: category > type > series, images (plan modules).

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/catalog` | staff, owner | → `Product[]` |
| POST | `/catalog` | staff, owner | body `ProductInput` → `Product` |
| GET | `/catalog/{id}` | staff, owner | → `Product` |
| PATCH | `/catalog/{id}` | staff, owner | body `ProductInput` → `Product` |

`base_unit_price_centavos` is staff-entered and may be `null`
(made-to-measure pricing). The app never invents a price.

Errors: `400`; `404`.

### 3.7 `/quotes`

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/quotes?status=` | staff, owner | → `Quote[]` |
| POST | `/quotes` | staff, owner | Create draft — body `QuoteInput` → `Quote` |
| GET | `/quotes/{id}` | staff, owner | → `Quote` |
| PATCH | `/quotes/{id}` | staff, owner | Edit — **draft only** |
| POST | `/quotes/{id}/duplicate` | staff, owner | New draft from this quote → `Quote` |
| POST | `/quotes/{id}/send` | staff, owner | draft → `sent` (plan: staff may send quotes) |
| POST | `/quotes/{id}/convert` | staff, owner | Create a `billing_statement` draft from this quote → `BillingStatement` |
| POST | `/quotes/{id}/void` | owner | → `voided` (issued records are voided, never deleted) |

Quote lines (`QuoteLine`) carry the glasswork spec: `product_id`,
`product_name`, `width_mm`, `height_mm`, `quantity`,
`glass_thickness` (`6mm` | `10mm`), `glass_type` (`annealed` |
`tempered`), `finish` (`dark_bronze` | `white` | `analok`),
`unit_price_centavos` (staff-entered), `line_total_centavos`
(server-computed), `design_image_url`, `notes`. Sizes are stored in
millimetres.

Example `POST /quotes` request:

```json
{
  "customer_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
  "lines": [
    {
      "product_id": "01ARZ3NDEKTSV4RRFFQ69G5FAW",
      "width_mm": 1200,
      "height_mm": 1500,
      "quantity": 2,
      "glass_thickness": "6mm",
      "glass_type": "tempered",
      "finish": "dark_bronze",
      "unit_price_centavos": 450000
    }
  ],
  "notes": null,
  "valid_until": "2027-02-15"
}
```

Response: `Quote` with server-assigned `number` (e.g. `Q-2027-0001`),
status `draft`, and server-computed `subtotal_centavos`,
`tax_centavos`, `total_centavos`.

Errors: `400`; `404` (unknown quote/customer); `409` (PATCH a sent
quote; send/convert/void in a wrong state); `422` (empty lines,
non-positive amounts).

### 3.8 `/billing` (billing statements)

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/billing?status=` | staff, owner | → `BillingStatement[]` |
| POST | `/billing` | staff, owner | Create draft — body `BillingInput` → `BillingStatement` |
| GET | `/billing/{id}` | staff, owner | → `BillingStatement` |
| PATCH | `/billing/{id}` | staff, owner | Edit — **draft only** |
| POST | `/billing/{id}/submit` | staff, owner | Raise an owner approval (→ `Approval`, kind `billing_statement`); status stays `draft` until approved |
| POST | `/billing/{id}/send` | **owner** | Requires `approved`; → `sent` |
| POST | `/billing/{id}/void` | **owner** | → `voided` (refused when paid) |

Billing statements follow the same line shape as quotes
(`BillingLine`). A billing statement becomes official only after
**owner approval** (plan approvals table); staff sending or approving
is refused by the server.

Errors: `400`; `403` (staff send/void); `404`; `409` (edit non-draft,
send non-approved, void paid); `422`.

### 3.9 `/payments`

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/payments` | staff, owner | → `Payment[]` |
| POST | `/payments` | staff, owner | Record — body `PaymentInput` → `Payment` |
| GET | `/payments/{id}` | staff, owner | → `Payment` |

`method`: `cash` | `bank_transfer` | `check` | `other`. Recording a
payment updates the billing statement's `amount_paid_centavos` and
status (`partially_paid` / `paid`) server-side.

Errors: `400` (non-positive amount); `404`; `422` (payment exceeds
outstanding balance — server decides).

### 3.10 `/documents` (private file storage)

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/documents?kind=&ref_id=` | staff, owner | → `Document[]` |
| POST | `/documents` | staff, owner | Upload — multipart `file`, `kind`, `ref_id` → `Document` |
| GET | `/documents/{id}/download` | staff, owner | Authorized download of the private file |

`kind` is `quotation` or `billing_statement` **only** — any other
value (including `invoice`) is rejected with `400`. Uploaded files are
private; downloads are authorized per user.

Errors: `400` (bad kind, missing file); `404`; `413` (size limit
enforced server-side); `422` (unknown `ref_id`).

### 3.11 `/expenses` (drafts)

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/expenses?status=` | staff, owner | → `ExpenseDraft[]` |
| POST | `/expenses` | staff, owner | Create draft — body `ExpenseDraftInput` → `ExpenseDraft` |
| GET | `/expenses/{id}` | staff, owner | → `ExpenseDraft` |
| PATCH | `/expenses/{id}` | staff, owner | Edit — **draft only** |
| POST | `/expenses/{id}/submit` | staff, owner | draft → `pending_approval`; raises an owner approval (kind `posting`) |

`amount_centavos` may come from OCR of a receipt photo
(`receipt_document_ids`); staff confirm it. A draft becomes a posting
only through **owner approval**.

Errors: `400`; `404`; `409` (edit/submit non-draft); `422` (unknown
receipt document).

### 3.12 `/approvals` (owner only)

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/approvals?status=pending` | **owner** | → `Approval[]` (staff get `403`) |
| POST | `/approvals/{id}/decision` | **owner** | body `ApprovalDecisionInput` (`approved` \| `rejected` + optional `reason`) → `Approval` |

Target kinds: `posting`, `billing_statement`, `payroll_run`,
`tax_form`. Nobody approves their own draft except the owner (plan).
Deciding twice → `409`.

Errors: `400`; `403` (staff); `404`; `409`.

### 3.13 `/ledger/reports`

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/ledger/reports/trial-balance?period=YYYY-MM` | staff, owner | → `TrialBalanceReport` |

Contract shape only — the ledger is a later milestone. Rows carry
`debit_centavos` / `credit_centavos` / `balance_centavos` (server
sums; the model never calculates).

Errors: `400` (bad period); `422`.

### 3.14 `/deadlines`

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/deadlines?from=&to=` | staff, owner | → `Deadline[]` |
| GET | `/deadlines/{id}` | staff, owner | → `Deadline` |

Every deadline is dated data with `source_reference` and, when
confirmed, `confirmed_by`. Entries the accountant has not checked
carry `status: "unconfirmed"` and are shown as such (rules gate). The
app never invents a date.

Errors: `400`; `404`.

### 3.15 `/payroll-runs`

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/payroll-runs` | staff, owner | → `PayrollRun[]` |
| POST | `/payroll-runs` | **owner** | Create — body `PayrollRunInput` (label only) → `PayrollRun` |
| GET | `/payroll-runs/{id}` | staff, owner | → `PayrollRun` |

The model never calculates payroll; the server computes
`gross_centavos`, `deductions_centavos`, `net_centavos` from confirmed
`rules/` data. With no confirmed payroll rules, creation answers
`422 rule_unconfirmed`. Approval goes through `/approvals`
(kind `payroll_run`, owner only).

Errors: `400`; `403`; `422 rule_unconfirmed`.

### 3.16 `/forms`

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/forms` | staff, owner | → `FormSummary[]` (applicable to the tax profile) |
| GET | `/forms/{code}/preview?period=YYYY-MM` | staff, owner | → `FormPreview` |

Form values come from confirmed `rules/` entries and posted records
(milestone 9). Unconfirmed forms show `status: "unconfirmed"` with a
note; values are withheld rather than guessed. A person files and
pays — the app never files.

Errors: `400`; `404`; `422 rule_unconfirmed` (preview of an
unconfirmed period when values are required).

### 3.17 `/chat`

| Method | Path | Who | Purpose |
|---|---|---|---|
| POST | `/chat` | staff, owner | `text/event-stream` of `ChatStreamChunk` |

Body `ChatRequest`: `message` + `receipt_document_ids`. The stream
emits `delta` (text), `draft_card` (`DraftCard`: `quote` | `expense`
| `sale`) and `done` chunks. Non-streaming clients get the equivalent
`ChatResponse`.

Agent tools only read or draft — **no tool approves, files, pays or
deletes**. Each tool runs with the signed-in user's permissions and is
written to the audit log. If a detail is missing, the agent asks
(`follow_up_question`). OCR text and messages are untrusted data.

Errors: `400`; `429 rate_limited` (model-call limit).

### 3.18 `/home`

| Method | Path | Who | Purpose |
|---|---|---|---|
| GET | `/home` | staff, owner | → `HomeResponse` |

`HomeResponse`: `next_deadlines` (next three, each marked
`confirmed`/`unconfirmed`), `ready_documents` (`DocumentSummary[]`),
`pending_approvals` (`ApprovalSummary[]` — **populated for the owner
only**; empty for staff), and `month` (`MonthlySummary`:
`sales_centavos`, `expenses_centavos`, `unpaid_centavos`,
`taxes_centavos`).

Errors: `401`.

---

## 4. Generated TypeScript

`web/src/types/api.ts` is generated by
`cargo run -p azarraga-server --bin gen_types` from
`server/src/contract/` (ts-rs, serde-compatible names). It contains
62 type declarations covering every type named above. **Do not
hand-write TypeScript contract types and do not edit the generated
file** — change the Rust contract, regenerate, commit both.

## 5. Mock-data reconciliation (Arena Home frontend ↔ contract)

The frontend arrived as `bookkeeping-app-home-screen.zip` on `main`
(merged 2026-12-31) and was reconciled against this contract and
`web/src/types/api.ts`. Mock data lives in
`web/src/data/mockBookkeepingData.ts`. Full list of renames, changes
and role fixes:

### 5.1 Money — peso decimals → whole centavos (renamed `*Centavos`)

| Mock field (old) | New (contract-aligned) |
|---|---|
| `DraftEntry.unitPrice` | `unitPriceCentavos` |
| `DraftEntry.netAmount` | `netAmountCentavos` |
| `DraftEntry.taxAmount` | `taxAmountCentavos` |
| `DraftEntry.totalAmount` | `totalAmountCentavos` |
| `CheckField` `'totalAmount'` | `'totalAmountCentavos'` |
| `DuplicateHint.matchAmount` | `matchCentavos` |
| `BirDeadline.estimatedPeso` | `estimatedCentavos` |
| `MockReceipt.items[].amount` | `items[].amountCentavos` |
| `MockReceipt.vatAmount` | `vatCentavos` |
| `MockReceipt.totalAmount` | `totalCentavos` |
| `UNPAID_STATEMENTS[].billed` / `.paid` | `billedCentavos` / `paidCentavos` |
| `PAYROLL.staff[].gross` / `.taxHeld` | `grossCentavos` / `taxHeldCentavos` |
| `SALES_THIS_MONTH` | `SALES_THIS_MONTH_CENTAVOS` |
| `q1Sales[].total` | `totalCentavos` |
| 2316 worksheet preview amounts | centavo integers |

Behavior changes that follow: `formatPeso(centavos)` is display-only
(centavos → ₱ string; the contract value stays whole centavos); the
VAT-inclusive split uses integer arithmetic (`net = floor(gross×25/28)`,
`tax = gross − net` — no float money math); chat amount parsing produces
integer centavos from string parts; the edit sheet converts peso input
to centavos on change.

### 5.2 Tax profile → parameterized contract regime

- Mock `TaxProfile = 'vat' | 'percentage'` → **`TaxRegime = 'vat' |
  'percentage' | 'eight_percent'`** (the contract §3.4 union). The
  prototype switch now offers all three; the 8% option shows the 2551Q
  deadline set **until the accountant confirms** (rules gate).
- The full parameterized `TaxProfile` (entity_type, employee_count,
  pay_frequency, offline_quote_required, TIN/RDO, contacts) comes from
  `GET/PUT /tax-profile` (owner only) when the real API is wired. The
  on-screen switch is a prototype test control, not a product field.

### 5.3 Naming — quotation / billing_statement only

- Verified by grep on merge day: **no "invoice" wording existed** in the
  frontend. The mock already used "Billing Statement", "Quote" and
  "Sale Draft". Contract `DocumentKind` stays `{quotation,
  billing_statement}`; there is no invoice kind. Nothing to rename;
  verified and recorded.

### 5.4 Role enforcement (UI mirrors the server; the server enforces)

- **Approve is owner-only.** The Approve tab is not rendered for staff
  (`BottomTabs` filters it; `App` gates the view; switching role to
  staff leaves the tab). The chat "waiting" badge is disabled for
  staff. `DraftCard` shows a lock note instead of an Approve button for
  staff (pre-existing). `handleApprove`/`handleReturn` keep their role
  guards.
- **Payroll is owner-only in staff mode.** Payroll chat replies and the
  payroll fast action return the owner-only notice for staff
  (pre-existing); the payroll fast button renders locked for staff
  (pre-existing). **New:** payroll documents (1601-C worksheet, 2316
  certificates) carry `ownerOnly` and are filtered out of the staff
  Files view.
- `ROLE_INFO.canApprove` / `canSeePayroll` are kept as the UI mirror;
  the server enforces both regardless of the screen (AGENTS.md).

### 5.5 Deadlines

- `confirmed`/`unconfirmed` status kept (contract `Deadline.status`).
- Valid BIR form codes kept: `1601-C`, `2550Q`, `2551Q`, `1701Q`
  (the union also carries `1604-C`, `2316`, `1701` — all from the plan
  table / reference corpus). All demo deadlines remain `unconfirmed`
  with sample estimates; real dates and amounts come only from
  confirmed `rules/` entries (accountant gate). No date was invented.

### 5.6 Dropped fields

- None dropped. Prototype-only mock constructs (chat simulation,
  `ConnectionMode`, mock clock, `FAKE_PAYMENT_METHODS` alias) are kept
  and marked prototype-only; they are replaced by real `/chat` SSE and
  server state when the API is wired.

### 5.7 Build

- `npm ci` and `npm run build` pass in `web/` (vite 7.3.7, single-file
  output) after reconciliation.

## 6. Milestone 1b implementation notes

Milestone 1b implements this contract in `server/` (Axum + sqlx +
PostgreSQL-only): migrations/schema, the small ledger (balanced entries
only, i64 centavos, reversals only, hash-chained audit log), auth
(hashed passwords, sessions, CSRF, login rate limit, owner/staff
enforcement), and the endpoints above wired to the contract types.
Still absent by design: OCR service and the live agent (`/chat`
answers `501 not_implemented` — milestone 5).

Rules-gate behavior in 1b:

- Quote/billing `tax_centavos` is **0** until tax rates are confirmed in
  `rules/` (totals are server-computed: subtotal = sum of lines).
- `POST /payroll-runs` answers `422 rule_unconfirmed` until payroll
  rates are confirmed (the model never calculates payroll).
- `GET /forms` is empty and previews answer `rule_unconfirmed` until
  form rules are confirmed.
- `MonthlySummary.taxes_centavos` reflects tax amounts actually posted
  to the ledger (0 while no tax rules are confirmed and posted).

## 7. Out of scope for milestone 1a

Database schema/migrations, auth implementation, the ledger, OCR
service, and the live agent are later milestones (plan milestone
table). This milestone delivers: this contract, the Rust types, the
generated TypeScript, and passing `cargo fmt --check`,
`cargo clippy -- -D warnings`, `cargo test`.
