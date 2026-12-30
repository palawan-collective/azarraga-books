# Rules register

Status: **unconfirmed only** (milestone 0, 2026-12-31).

This folder is the gate for tax, payroll, deadline, and statutory rules used by
Azarraga Books. A rule may not be coded into a calculation, deadline, form,
invoice, or report until it has been checked and signed off by the company's
accountant.

## Current state

- Every rule in [`unconfirmed.json`](./unconfirmed.json) has
  `"status": "unconfirmed"`, `"usable": false`, and
  `"verified_by_accountant": false`.
- No statutory rate, threshold, contribution table, withholding table, filing
  deadline, holiday adjustment, or BIR form validation is approved for use.
- Rules were identified from `buwiz-forms` and `Wagecraft` during milestone 0
  reference review. They are recorded here so they are not lost, **not**
  because they are trusted.
- `rules/` is data only. It contains no executable code and is not wired into
  the application.

## Promotion rule

To move a rule out of `unconfirmed`, the accountant must supply or confirm:

1. the exact rule (form, rate, bracket, deadline rule, or holiday list);
2. the official issuing body, issuance number, and source URL or document copy;
3. the effectivity date and any amendment or repeal already on record;
4. how it applies to Azarraga Glass and Aluminum (tax type, taxpayer
   classification, registration status, and period);
5. the accountant's name/role and confirmation date.

Only then may an entry change to `confirmed`, with those fields filled in. A
confirmed rule still needs an automated test and a dated effective range before
it is used in production.

## Out of scope for this milestone

No application code, database tables, or frontend flows read this folder yet.
The built-in tax calendar, BIR form rules, and payroll calculations from the
reference repositories remain **disabled and unused**.
