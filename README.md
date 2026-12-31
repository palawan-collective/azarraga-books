# Azarraga Books

Backend for a private BIR/bookkeeping web app for **Azarraga Glass and
Aluminum** (Puerto Princesa, PH). Staff use it from phones: chat box,
deadlines, documents, dashboards. The frontend is built separately by
arena.ai.

**Status: milestone 0 approved; milestone 1a (API contract) merged; milestone
1b (server implementation + frontend integration) on branch `milestone-1b`,
awaiting developer review.**

## Read first

- [`docs/decisions.md`](./docs/decisions.md) — all milestone-0 findings, test
  results, gaps, and the recommendation. This is the decision document the
  owner signs off on.
- [`rules/README.md`](./rules/README.md) and
  [`rules/unconfirmed.json`](./rules/unconfirmed.json) — the rules gate.
  **No tax, payroll, deadline, or BIR rule from any reference repository may
  be used until the company's accountant supplies and verifies it.**

## Stack (planned, not yet built)

Rust + Axum, PostgreSQL persistence (SQLite acceptable for local drafts),
Python/PaddleOCR for receipt capture. Money is `i64` centavos. Journal entries
must balance. Agents only draft; the owner approves.

## Reference repositories (untouched clones, do not edit)

| Repo | Local clone | Commit |
|---|---|---|
| Ledgers (`Ledgers-sh/ledgers`) | `C:\Users\growp\refs\ledgers` | `2e0ceb4` |
| buwiz-forms (`uriahg17/buwiz-forms`) | `C:\Users\growp\refs\buwiz-forms` | `00a2003` |
| Wagecraft (`Xyjor/Wagecraft`) | `C:\Users\growp\refs\wagecraft` | `57d8faa` |

## Environment

Portable toolchains live under `C:\Users\growp\toolchains` (Rust 1.98.1 GNU
for Ledgers, Rust 1.99.0 for buwiz-forms, PostgreSQL 17.6 at
`127.0.0.1:5433`, trust auth, user `postgres`). Dot-source
`C:\Users\growp\toolchains\env.ps1` in a shell before running cargo/psql.
No Docker, no VPS.

## Integration status

- Nothing is wired up yet. Milestone 1 follows the plan's scope, starting with
  `docs/API.md`: API contract, database, login, roles, audit log. Rust types
  are the source; TypeScript is generated from them.
- Documents are called **quotation** and **billing statement** — never
  "official invoice" (plan terminology, decided by the owner 2026-12-31).
- Owner-only approval is decided: staff and agents cannot approve; the server
  enforces this, not the screen.
- PostgreSQL only. No SQLite in this project.
- No `.env` secrets, no customer data, and no invented rates or deadlines in
  this repository.
