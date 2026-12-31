-- Milestone 1b initial schema. PostgreSQL only.
-- Money is BIGINT whole centavos (i64). Dates/times are ISO-8601 TEXT.
-- Documents are quotation | billing_statement only — there is no invoice kind.
-- The journal is append-only: corrections are reversals, never edits or deletes.

CREATE TABLE users (
    id           TEXT PRIMARY KEY,
    email        TEXT NOT NULL UNIQUE,
    name         TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role         TEXT NOT NULL CHECK (role IN ('owner', 'staff')),
    active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at   TEXT NOT NULL
);

CREATE TABLE sessions (
    id          TEXT PRIMARY KEY,
    user_id     TEXT NOT NULL REFERENCES users(id),
    token_hash  TEXT NOT NULL UNIQUE,
    csrf_token  TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    expires_at  TEXT NOT NULL,
    revoked_at  TEXT
);
CREATE INDEX sessions_user_idx ON sessions(user_id);

-- One row only (id is forced to 'singleton').
CREATE TABLE tax_profile (
    id                     TEXT PRIMARY KEY CHECK (id = 'singleton'),
    entity_type            TEXT NOT NULL CHECK (entity_type IN ('sole_prop', 'corporation')),
    tax_regime             TEXT NOT NULL CHECK (tax_regime IN ('vat', 'percentage', 'eight_percent')),
    employee_count         INTEGER NOT NULL CHECK (employee_count >= 0),
    pay_frequency          TEXT NOT NULL CHECK (pay_frequency IN ('weekly', 'semi_monthly', 'monthly')),
    offline_quote_required BOOLEAN NOT NULL DEFAULT FALSE,
    legal_name             TEXT NOT NULL,
    trade_name             TEXT,
    address                TEXT,
    tin                    TEXT,
    rdo_code               TEXT,
    email                  TEXT,
    contact_number         TEXT,
    updated_at             TEXT NOT NULL
);

CREATE TABLE customers (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    contact_name TEXT,
    phone        TEXT,
    email        TEXT,
    address      TEXT,
    notes        TEXT,
    created_at   TEXT NOT NULL
);

CREATE TABLE products (
    id                      TEXT PRIMARY KEY,
    category                TEXT NOT NULL,
    product_type            TEXT NOT NULL,
    series                  TEXT NOT NULL,
    name                    TEXT NOT NULL,
    description             TEXT,
    images                  JSON NOT NULL DEFAULT '[]',
    base_unit_price_centavos BIGINT,
    active                  BOOLEAN NOT NULL DEFAULT TRUE,
    created_at              TEXT NOT NULL,
    updated_at              TEXT NOT NULL
);

CREATE TABLE quotes (
    id                TEXT PRIMARY KEY,
    number            TEXT NOT NULL UNIQUE,
    customer_id       TEXT NOT NULL REFERENCES customers(id),
    status            TEXT NOT NULL CHECK (status IN ('draft', 'sent', 'accepted', 'declined', 'converted', 'voided')),
    subtotal_centavos BIGINT NOT NULL CHECK (subtotal_centavos >= 0),
    tax_centavos      BIGINT NOT NULL CHECK (tax_centavos >= 0),
    total_centavos    BIGINT NOT NULL CHECK (total_centavos >= 0),
    notes             TEXT,
    valid_until       TEXT,
    created_by        TEXT NOT NULL REFERENCES users(id),
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL,
    sent_at           TEXT
);

CREATE TABLE quote_lines (
    id                  TEXT PRIMARY KEY,
    quote_id            TEXT NOT NULL REFERENCES quotes(id),
    product_id          TEXT REFERENCES products(id),
    product_name        TEXT NOT NULL,
    width_mm            BIGINT NOT NULL CHECK (width_mm > 0),
    height_mm           BIGINT NOT NULL CHECK (height_mm > 0),
    quantity            INTEGER NOT NULL CHECK (quantity > 0),
    glass_thickness     TEXT NOT NULL CHECK (glass_thickness IN ('6mm', '10mm')),
    glass_type          TEXT NOT NULL CHECK (glass_type IN ('annealed', 'tempered')),
    finish              TEXT NOT NULL CHECK (finish IN ('dark_bronze', 'white', 'analok')),
    unit_price_centavos BIGINT NOT NULL CHECK (unit_price_centavos >= 0),
    line_total_centavos BIGINT NOT NULL CHECK (line_total_centavos >= 0),
    design_image_url    TEXT,
    notes               TEXT
);
CREATE INDEX quote_lines_quote_idx ON quote_lines(quote_id);

CREATE TABLE billing_statements (
    id                  TEXT PRIMARY KEY,
    number              TEXT NOT NULL UNIQUE,
    customer_id         TEXT NOT NULL REFERENCES customers(id),
    quote_id            TEXT REFERENCES quotes(id),
    status              TEXT NOT NULL CHECK (status IN ('draft', 'approved', 'sent', 'partially_paid', 'paid', 'voided')),
    subtotal_centavos   BIGINT NOT NULL CHECK (subtotal_centavos >= 0),
    tax_centavos        BIGINT NOT NULL CHECK (tax_centavos >= 0),
    total_centavos      BIGINT NOT NULL CHECK (total_centavos >= 0),
    amount_paid_centavos BIGINT NOT NULL DEFAULT 0 CHECK (amount_paid_centavos >= 0),
    notes               TEXT,
    issued_at           TEXT,
    due_at              TEXT,
    created_by          TEXT NOT NULL REFERENCES users(id),
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL,
    approved_by         TEXT REFERENCES users(id),
    approved_at         TEXT
);

CREATE TABLE billing_lines (
    id                  TEXT PRIMARY KEY,
    billing_id          TEXT NOT NULL REFERENCES billing_statements(id),
    product_id          TEXT REFERENCES products(id),
    product_name        TEXT NOT NULL,
    width_mm            BIGINT NOT NULL CHECK (width_mm > 0),
    height_mm           BIGINT NOT NULL CHECK (height_mm > 0),
    quantity            INTEGER NOT NULL CHECK (quantity > 0),
    glass_thickness     TEXT NOT NULL CHECK (glass_thickness IN ('6mm', '10mm')),
    glass_type          TEXT NOT NULL CHECK (glass_type IN ('annealed', 'tempered')),
    finish              TEXT NOT NULL CHECK (finish IN ('dark_bronze', 'white', 'analok')),
    unit_price_centavos BIGINT NOT NULL CHECK (unit_price_centavos >= 0),
    line_total_centavos BIGINT NOT NULL CHECK (line_total_centavos >= 0),
    design_image_url    TEXT,
    notes               TEXT
);
CREATE INDEX billing_lines_billing_idx ON billing_lines(billing_id);

CREATE TABLE payments (
    id                   TEXT PRIMARY KEY,
    billing_statement_id TEXT REFERENCES billing_statements(id),
    customer_id          TEXT REFERENCES customers(id),
    amount_centavos      BIGINT NOT NULL CHECK (amount_centavos > 0),
    method               TEXT NOT NULL CHECK (method IN ('cash', 'bank_transfer', 'check', 'other')),
    received_at          TEXT NOT NULL,
    reference            TEXT,
    recorded_by          TEXT NOT NULL REFERENCES users(id),
    notes                TEXT
);
CREATE INDEX payments_billing_idx ON payments(billing_statement_id);

-- Private file storage. kind is quotation | billing_statement only.
CREATE TABLE documents (
    id            TEXT PRIMARY KEY,
    kind          TEXT NOT NULL CHECK (kind IN ('quotation', 'billing_statement')),
    ref_id        TEXT NOT NULL,
    file_name     TEXT NOT NULL,
    content_type  TEXT NOT NULL,
    size_bytes    BIGINT NOT NULL CHECK (size_bytes >= 0),
    storage_path  TEXT NOT NULL,
    uploaded_by   TEXT NOT NULL REFERENCES users(id),
    created_at    TEXT NOT NULL
);
CREATE INDEX documents_ref_idx ON documents(ref_id);

CREATE TABLE expense_drafts (
    id                   TEXT PRIMARY KEY,
    vendor_name          TEXT,
    description          TEXT NOT NULL,
    amount_centavos      BIGINT CHECK (amount_centavos IS NULL OR amount_centavos > 0),
    category             TEXT,
    expense_date         TEXT,
    receipt_document_ids JSON NOT NULL DEFAULT '[]',
    status               TEXT NOT NULL CHECK (status IN ('draft', 'pending_approval', 'approved', 'rejected')),
    created_by           TEXT NOT NULL REFERENCES users(id),
    created_at           TEXT NOT NULL,
    updated_at           TEXT NOT NULL,
    submitted_at         TEXT,
    decided_by           TEXT REFERENCES users(id),
    decided_at           TEXT,
    decision_reason      TEXT
);

CREATE TABLE employees (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    email      TEXT,
    active     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE payroll_runs (
    id                 TEXT PRIMARY KEY,
    period_label       TEXT NOT NULL,
    pay_frequency      TEXT NOT NULL CHECK (pay_frequency IN ('weekly', 'semi_monthly', 'monthly')),
    status             TEXT NOT NULL CHECK (status IN ('draft', 'pending_approval', 'approved', 'rejected')),
    employee_count     INTEGER NOT NULL CHECK (employee_count >= 0),
    gross_centavos     BIGINT NOT NULL CHECK (gross_centavos >= 0),
    deductions_centavos BIGINT NOT NULL CHECK (deductions_centavos >= 0),
    net_centavos       BIGINT NOT NULL CHECK (net_centavos >= 0),
    notes              TEXT,
    created_by         TEXT NOT NULL REFERENCES users(id),
    created_at         TEXT NOT NULL,
    approved_by        TEXT REFERENCES users(id),
    approved_at        TEXT
);

-- Deadlines: dated data with source + checker. Unconfirmed until the
-- accountant checks it (rules gate); the app never invents a date.
CREATE TABLE deadlines (
    id               TEXT PRIMARY KEY,
    code             TEXT NOT NULL,
    title            TEXT NOT NULL,
    description      TEXT,
    due_date         TEXT NOT NULL,
    period           TEXT,
    status           TEXT NOT NULL CHECK (status IN ('confirmed', 'unconfirmed')),
    source_reference TEXT,
    confirmed_by     TEXT,
    confirmed_at     TEXT
);

CREATE TABLE approvals (
    id             TEXT PRIMARY KEY,
    target_kind    TEXT NOT NULL CHECK (target_kind IN ('posting', 'billing_statement', 'payroll_run', 'tax_form')),
    target_id      TEXT NOT NULL,
    status         TEXT NOT NULL CHECK (status IN ('pending', 'approved', 'rejected')),
    requested_by   TEXT NOT NULL REFERENCES users(id),
    requested_at   TEXT NOT NULL,
    decided_by     TEXT REFERENCES users(id),
    decided_at     TEXT,
    decision_reason TEXT
);
CREATE INDEX approvals_target_idx ON approvals(target_kind, target_id);

-- Chart of accounts (starter chart; the owner/accountant adjusts later).
CREATE TABLE accounts (
    number         TEXT PRIMARY KEY,
    name           TEXT NOT NULL,
    account_type   TEXT NOT NULL CHECK (account_type IN ('asset', 'liability', 'equity', 'income', 'expense')),
    normal_balance TEXT NOT NULL CHECK (normal_balance IN ('debit', 'credit')),
    active         BOOLEAN NOT NULL DEFAULT TRUE,
    created_at     TEXT NOT NULL,
    updated_at     TEXT NOT NULL
);

-- The small ledger: balanced entries only, reversals only, append-only.
CREATE TABLE journal_entries (
    id           TEXT PRIMARY KEY,
    entry_date   TEXT NOT NULL,
    description  TEXT NOT NULL,
    source       TEXT NOT NULL CHECK (source IN ('manual', 'expense', 'billing', 'payroll', 'reversal')),
    external_id  TEXT UNIQUE,
    reversal_of  TEXT REFERENCES journal_entries(id),
    created_by   TEXT NOT NULL REFERENCES users(id),
    created_at   TEXT NOT NULL
);
CREATE INDEX journal_entries_date_idx ON journal_entries(entry_date);

CREATE TABLE journal_lines (
    id              TEXT PRIMARY KEY,
    entry_id        TEXT NOT NULL REFERENCES journal_entries(id),
    account_number  TEXT NOT NULL REFERENCES accounts(number),
    side            TEXT NOT NULL CHECK (side IN ('debit', 'credit')),
    amount_centavos BIGINT NOT NULL CHECK (amount_centavos > 0),
    memo            TEXT
);
CREATE INDEX journal_lines_entry_idx ON journal_lines(entry_id);

-- Hash-chained audit log: append-only.
CREATE TABLE audit_events (
    seq       BIGINT PRIMARY KEY,
    prev_hash TEXT NOT NULL,
    hash      TEXT NOT NULL,
    event     JSON NOT NULL,
    at        TEXT NOT NULL
);

-- ── Immutability: the journal and the audit log are never updated or deleted.
CREATE FUNCTION reject_mutation() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION '% is append-only: % is immutable', TG_TABLE_NAME, TG_OP;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER journal_entries_no_update BEFORE UPDATE ON journal_entries
    FOR EACH ROW EXECUTE FUNCTION reject_mutation();
CREATE TRIGGER journal_entries_no_delete BEFORE DELETE ON journal_entries
    FOR EACH ROW EXECUTE FUNCTION reject_mutation();
CREATE TRIGGER journal_lines_no_update BEFORE UPDATE ON journal_lines
    FOR EACH ROW EXECUTE FUNCTION reject_mutation();
CREATE TRIGGER journal_lines_no_delete BEFORE DELETE ON journal_lines
    FOR EACH ROW EXECUTE FUNCTION reject_mutation();
CREATE TRIGGER audit_events_no_update BEFORE UPDATE ON audit_events
    FOR EACH ROW EXECUTE FUNCTION reject_mutation();
CREATE TRIGGER audit_events_no_delete BEFORE DELETE ON audit_events
    FOR EACH ROW EXECUTE FUNCTION reject_mutation();

-- ── Balance invariant: checked at commit, so a transaction can insert the
-- entry row first and its lines after. Unbalanced entries can never commit.
CREATE FUNCTION check_entry_balanced() RETURNS trigger AS $$
DECLARE
    diff BIGINT;
BEGIN
    SELECT COALESCE(SUM(CASE WHEN side = 'debit' THEN amount_centavos ELSE -amount_centavos END), 0)
      INTO diff
      FROM journal_lines
     WHERE entry_id = NEW.id;
    IF diff <> 0 THEN
        RAISE EXCEPTION 'journal entry % is unbalanced by % centavos', NEW.id, diff;
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE CONSTRAINT TRIGGER journal_entries_balanced AFTER INSERT ON journal_entries
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_entry_balanced();

-- ── Starter chart of accounts (structure, not rates — no rates are seeded).
INSERT INTO accounts (number, name, account_type, normal_balance, active, created_at, updated_at) VALUES
    ('1010', 'Cash',                 'asset',     'debit',  TRUE, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
    ('1100', 'Accounts receivable',  'asset',     'debit',  TRUE, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
    ('2010', 'Accounts payable',     'liability', 'credit', TRUE, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
    ('4010', 'Sales revenue',        'income',    'credit', TRUE, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
    ('5010', 'Operating expenses',   'expense',   'debit',  TRUE, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
