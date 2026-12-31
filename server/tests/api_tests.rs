//! Milestone 1b integration tests. PostgreSQL only (required by the
//! stack decision). Run against a throwaway database:
//!
//! ```sh
//! cargo test --test api_tests
//! ```
//!
//! Tests are serialized (shared database) and truncate business tables
//! before each test; the chart of accounts is preserved. All data is
//! invented test data — no real client data, TINs or receipts.

use axum::{
    Router,
    body::Body,
    http::{HeaderValue, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::PgPool;
use std::sync::OnceLock;
use tower::ServiceExt;

use azarraga_server::{api, audit, auth, error::AppError, ledger, state};
use ledger::{PostEntry, PostLine, Side};

const TEST_DATABASE_URL: &str = "postgres://postgres@127.0.0.1:5433/azarraga_test";

const OWNER_EMAIL: &str = "owner-test@example.test";
const OWNER_PASSWORD: &str = "owner-pass-123";
const STAFF_EMAIL: &str = "staff-test@example.test";
const STAFF_PASSWORD: &str = "staff-pass-123";
const OWNER_ID: &str = "owner-test-0001";
const STAFF_ID: &str = "staff-test-0001";

fn serial() -> &'static tokio::sync::Mutex<()> {
    static SERIAL: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    SERIAL.get_or_init(|| tokio::sync::Mutex::new(()))
}

fn test_database_url() -> String {
    std::env::var("AZARRAGA_TEST_DATABASE_URL").unwrap_or_else(|_| TEST_DATABASE_URL.to_string())
}

async fn body_bytes(response: axum::response::Response) -> Vec<u8> {
    response
        .into_body()
        .collect()
        .await
        .expect("body collects")
        .to_bytes()
        .to_vec()
}

async fn json_body(response: axum::response::Response) -> Value {
    serde_json::from_slice(&body_bytes(response).await).expect("JSON body")
}

fn request(
    method: Method,
    uri: &str,
    body: Option<Value>,
    cookie: Option<&str>,
    csrf: Option<&str>,
) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    if let Some(csrf) = csrf {
        builder = builder.header(
            "x-csrf-token",
            HeaderValue::from_str(csrf).expect("csrf header"),
        );
    }
    if body.is_some() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    let body = match body {
        Some(value) => Body::from(serde_json::to_vec(&value).expect("serialize body")),
        None => Body::from(Vec::<u8>::new()),
    };
    builder.body(body).expect("request builds")
}

struct Session {
    cookie: String,
    csrf: String,
}

/// Signs in; returns the session (cookie header + CSRF token) and body.
async fn login(app: &Router, email: &str, password: &str) -> (Session, Value) {
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/auth/login",
            Some(json!({ "email": email, "password": password })),
            None,
            None,
        ))
        .await
        .expect("login request");
    let status = response.status();
    let cookie_headers: Vec<String> = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .map(|value| value.to_string())
        .collect();
    let body = json_body(response).await;
    assert_eq!(status, StatusCode::OK, "login failed: {body}");

    let mut session = String::new();
    let mut csrf = String::new();
    for cookie in &cookie_headers {
        let pair = cookie.split(';').next().expect("cookie pair");
        let (name, value) = pair.split_once('=').expect("name=value");
        match name {
            "az_session" => session = value.to_string(),
            "az_csrf" => csrf = value.to_string(),
            _ => {}
        }
    }
    assert!(!session.is_empty() && !csrf.is_empty(), "cookies set");
    (
        Session {
            // The Cookie header must carry the cookie name, not the raw value.
            cookie: format!("az_session={session}"),
            csrf,
        },
        body,
    )
}

/// Connects, migrates, truncates business tables and seeds the two
/// test users. The chart of accounts (migration seed) is preserved.
async fn setup() -> (Router, PgPool) {
    let url = test_database_url();
    let pool = PgPool::connect(&url).await.expect("connect test database");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("migrations");
    sqlx::query(
        "TRUNCATE audit_events, journal_lines, journal_entries, approvals, deadlines, \
                payroll_runs, employees, expense_drafts, documents, payments, billing_lines, \
                billing_statements, quote_lines, quotes, products, customers, tax_profile, \
                sessions, users RESTART IDENTITY CASCADE",
    )
    .execute(&pool)
    .await
    .expect("truncate");

    for (id, email, password, role) in [
        (OWNER_ID, OWNER_EMAIL, OWNER_PASSWORD, "owner"),
        (STAFF_ID, STAFF_EMAIL, STAFF_PASSWORD, "staff"),
    ] {
        let hash = auth::hash_password(password).expect("hash test password");
        sqlx::query(
            "INSERT INTO users (id, email, name, password_hash, role, active, created_at) \
             VALUES ($1, $2, $3, $4, $5, TRUE, '2026-01-01T00:00:00Z')",
        )
        .bind(id)
        .bind(email)
        .bind(if role == "owner" {
            "Test Owner"
        } else {
            "Test Staff"
        })
        .bind(&hash)
        .bind(role)
        .execute(&pool)
        .await
        .expect("seed user");
    }

    let config = state::Config {
        database_url: url,
        listen_addr: "127.0.0.1:0".to_string(),
        data_dir: std::env::temp_dir().join(format!("azarraga-test-{}", state::new_id())),
        owner_email: None,
        owner_password: None,
    };
    let app_state = state::AppState::new(pool.clone(), config);
    (api::router(app_state), pool)
}

/// Creates a customer; returns its id.
async fn create_customer(app: &Router, session: &Session) -> String {
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/customers",
            Some(json!({ "name": "Test Customer" })),
            Some(&session.cookie),
            Some(&session.csrf),
        ))
        .await
        .expect("create customer");
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await["id"]
        .as_str()
        .expect("customer id")
        .to_string()
}

fn glasswork_line() -> Value {
    json!({
        "product_name": "Test casement window",
        "width_mm": 1200,
        "height_mm": 1500,
        "quantity": 1,
        "glass_thickness": "6mm",
        "glass_type": "tempered",
        "finish": "dark_bronze",
        "unit_price_centavos": 100000
    })
}

// ── 1. Auth + sessions ───────────────────────────────────────────────────────

#[tokio::test]
async fn auth_session_works() {
    let _guard = serial().lock().await;
    let (app, _pool) = setup().await;

    let (session, body) = login(&app, OWNER_EMAIL, OWNER_PASSWORD).await;
    assert_eq!(body["user"]["email"], json!(OWNER_EMAIL));
    assert_eq!(body["user"]["role"], json!("owner"));
    assert!(body["token"].as_str().is_some());

    // Wrong password is refused (generic 401).
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/auth/login",
            Some(json!({ "email": OWNER_EMAIL, "password": "wrong-password" })),
            None,
            None,
        ))
        .await
        .expect("bad login");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // /me with the session cookie.
    let response = app
        .clone()
        .oneshot(request(
            Method::GET,
            "/me",
            None,
            Some(&session.cookie),
            None,
        ))
        .await
        .expect("me");
    assert_eq!(response.status(), StatusCode::OK);
    let me = json_body(response).await;
    assert_eq!(me["id"], json!(OWNER_ID));

    // No cookie → 401.
    let response = app
        .clone()
        .oneshot(request(Method::GET, "/me", None, None, None))
        .await
        .expect("me anon");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // Logout revokes the session.
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/auth/logout",
            None,
            Some(&session.cookie),
            Some(&session.csrf),
        ))
        .await
        .expect("logout");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(request(
            Method::GET,
            "/me",
            None,
            Some(&session.cookie),
            None,
        ))
        .await
        .expect("me after logout");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

// ── 2. CSRF on mutations ────────────────────────────────────────────────────

#[tokio::test]
async fn mutations_require_csrf_token() {
    let _guard = serial().lock().await;
    let (app, _pool) = setup().await;
    let (session, _body) = login(&app, STAFF_EMAIL, STAFF_PASSWORD).await;

    // Session cookie but no X-CSRF-Token → 403.
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/customers",
            Some(json!({ "name": "CSRF Test" })),
            Some(&session.cookie),
            None,
        ))
        .await
        .expect("csrf missing");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // Wrong token → 403.
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/customers",
            Some(json!({ "name": "CSRF Test" })),
            Some(&session.cookie),
            Some("not-the-token"),
        ))
        .await
        .expect("csrf wrong");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // Correct token → 201.
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/customers",
            Some(json!({ "name": "CSRF Test" })),
            Some(&session.cookie),
            Some(&session.csrf),
        ))
        .await
        .expect("csrf ok");
    assert_eq!(response.status(), StatusCode::CREATED);
}

// ── 3. Staff cannot approve; owner can ──────────────────────────────────────

#[tokio::test]
async fn staff_cannot_approve_owner_can() {
    let _guard = serial().lock().await;
    let (app, pool) = setup().await;
    let (staff, _staff_body) = login(&app, STAFF_EMAIL, STAFF_PASSWORD).await;

    let customer_id = create_customer(&app, &staff).await;
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/billing",
            Some(json!({
                "customer_id": customer_id,
                "quote_id": null,
                "lines": [glasswork_line()],
                "due_at": null,
                "notes": null
            })),
            Some(&staff.cookie),
            Some(&staff.csrf),
        ))
        .await
        .expect("create billing");
    assert_eq!(response.status(), StatusCode::CREATED);
    let billing = json_body(response).await;
    let billing_id = billing["id"].as_str().expect("billing id").to_string();
    assert_eq!(billing["status"], json!("draft"));
    assert_eq!(billing["subtotal_centavos"], json!(100000));

    // Staff submits it for owner approval.
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            &format!("/billing/{billing_id}/submit"),
            None,
            Some(&staff.cookie),
            Some(&staff.csrf),
        ))
        .await
        .expect("submit billing");
    assert_eq!(response.status(), StatusCode::OK);

    // Staff cannot list approvals (owner-only).
    let response = app
        .clone()
        .oneshot(request(
            Method::GET,
            "/approvals",
            None,
            Some(&staff.cookie),
            None,
        ))
        .await
        .expect("staff approvals");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // Find the pending approval.
    let approval_id: String = sqlx::query_scalar(
        "SELECT id FROM approvals WHERE target_kind = 'billing_statement' \
             AND target_id = $1 AND status = 'pending'",
    )
    .bind(&billing_id)
    .fetch_one(&pool)
    .await
    .expect("approval row");

    // Staff decision → 403 (the server enforces it, not the screen).
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            &format!("/approvals/{approval_id}/decision"),
            Some(json!({ "decision": "approved", "reason": null })),
            Some(&staff.cookie),
            Some(&staff.csrf),
        ))
        .await
        .expect("staff decision");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // Owner approves.
    let (owner, _owner_body) = login(&app, OWNER_EMAIL, OWNER_PASSWORD).await;
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            &format!("/approvals/{approval_id}/decision"),
            Some(json!({ "decision": "approved", "reason": null })),
            Some(&owner.cookie),
            Some(&owner.csrf),
        ))
        .await
        .expect("owner decision");
    assert_eq!(response.status(), StatusCode::OK);
    let decided = json_body(response).await;
    assert_eq!(decided["status"], json!("approved"));
    assert_eq!(decided["decided_by"], json!(OWNER_ID));

    // Billing statement is now approved; owner can send it.
    let response = app
        .clone()
        .oneshot(request(
            Method::GET,
            &format!("/billing/{billing_id}"),
            None,
            Some(&owner.cookie),
            None,
        ))
        .await
        .expect("get billing");
    let billing = json_body(response).await;
    assert_eq!(billing["status"], json!("approved"));

    // Deciding twice → 409.
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            &format!("/approvals/{approval_id}/decision"),
            Some(json!({ "decision": "rejected", "reason": "again" })),
            Some(&owner.cookie),
            Some(&owner.csrf),
        ))
        .await
        .expect("decide twice");
    assert_eq!(response.status(), StatusCode::CONFLICT);
}

// ── 4. Ledger: balanced, unbalanced rejected, reversal, audit chain ─────────

#[tokio::test]
async fn ledger_balances_rejects_unbalanced_reverses_and_audits() {
    let _guard = serial().lock().await;
    let (_app, pool) = setup().await;

    // Balanced entry posts.
    let entry_id = ledger::post_entry(
        &pool,
        PostEntry {
            entry_date: "2026-12-31".to_string(),
            description: "Test balanced sale".to_string(),
            source: "manual",
            external_id: None,
            lines: vec![
                PostLine {
                    account_number: "1010".to_string(),
                    side: Side::Debit,
                    amount_centavos: 100000,
                    memo: None,
                },
                PostLine {
                    account_number: "4010".to_string(),
                    side: Side::Credit,
                    amount_centavos: 100000,
                    memo: None,
                },
            ],
            created_by: OWNER_ID.to_string(),
        },
    )
    .await
    .expect("balanced entry posts");

    // Unbalanced entry is rejected by the service.
    let unbalanced = ledger::post_entry(
        &pool,
        PostEntry {
            entry_date: "2026-12-31".to_string(),
            description: "Test unbalanced".to_string(),
            source: "manual",
            external_id: None,
            lines: vec![
                PostLine {
                    account_number: "1010".to_string(),
                    side: Side::Debit,
                    amount_centavos: 100000,
                    memo: None,
                },
                PostLine {
                    account_number: "4010".to_string(),
                    side: Side::Credit,
                    amount_centavos: 99999,
                    memo: None,
                },
            ],
            created_by: OWNER_ID.to_string(),
        },
    )
    .await;
    assert!(
        matches!(unbalanced, Err(AppError::Unprocessable(_))),
        "unbalanced entry must be rejected: {unbalanced:?}"
    );

    // The database constraint trigger is the backstop: a raw unbalanced
    // insert cannot commit.
    let mut tx = pool.begin().await.expect("begin");
    sqlx::query(
        "INSERT INTO journal_entries (id, entry_date, description, source, created_by, created_at) \
         VALUES ('raw-unbalanced', '2026-12-31', 'raw', 'manual', $1, '2026-12-31T00:00:00Z')",
    )
    .bind(OWNER_ID)
    .execute(&mut *tx)
    .await
    .expect("raw entry insert");
    sqlx::query(
        "INSERT INTO journal_lines (id, entry_id, account_number, side, amount_centavos) \
         VALUES ('raw-line-1', 'raw-unbalanced', '1010', 'debit', 100), \
                 ('raw-line-2', 'raw-unbalanced', '4010', 'credit', 99)",
    )
    .execute(&mut *tx)
    .await
    .expect("raw lines insert");
    let commit = tx.commit().await;
    assert!(
        commit.is_err(),
        "unbalanced commit must fail the balance trigger"
    );

    // Reversal posts the mirror; the trial balance then nets to zero.
    let reversal_id = ledger::reverse_entry(&pool, &entry_id, OWNER_ID)
        .await
        .expect("reverse");
    let rows = ledger::trial_balance(&pool, "2026-12")
        .await
        .expect("trial balance");
    assert!(!rows.is_empty(), "trial balance has rows");
    for row in &rows {
        assert_eq!(
            row.balance_centavos, 0,
            "account {} must net to zero after reversal",
            row.account_code
        );
    }
    let _ = reversal_id;

    // The audit chain verifies.
    let verified = audit::verify(&pool).await.expect("audit chain verifies");
    assert!(verified.events >= 2, "post + reversal are audited");
    assert_eq!(verified.head_seq, verified.events);

    // Unknown account is refused.
    let bad_account = ledger::post_entry(
        &pool,
        PostEntry {
            entry_date: "2026-12-31".to_string(),
            description: "Bad account".to_string(),
            source: "manual",
            external_id: None,
            lines: vec![
                PostLine {
                    account_number: "9999".to_string(),
                    side: Side::Debit,
                    amount_centavos: 100,
                    memo: None,
                },
                PostLine {
                    account_number: "1010".to_string(),
                    side: Side::Credit,
                    amount_centavos: 100,
                    memo: None,
                },
            ],
            created_by: OWNER_ID.to_string(),
        },
    )
    .await;
    assert!(matches!(bad_account, Err(AppError::Unprocessable(_))));
}

// ── 5. Payroll gate ──────────────────────────────────────────────────────────

#[tokio::test]
async fn payroll_requires_confirmed_rules() {
    let _guard = serial().lock().await;
    let (app, _pool) = setup().await;
    let (owner, _body) = login(&app, OWNER_EMAIL, OWNER_PASSWORD).await;

    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/payroll-runs",
            Some(json!({ "period_label": "2027-01 first cutoff", "notes": null })),
            Some(&owner.cookie),
            Some(&owner.csrf),
        ))
        .await
        .expect("payroll create");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = json_body(response).await;
    assert_eq!(body["error"]["code"], json!("rule_unconfirmed"));
}

// ── 6. Chat is milestone 5 ───────────────────────────────────────────────────

#[tokio::test]
async fn chat_answers_not_implemented() {
    let _guard = serial().lock().await;
    let (app, _pool) = setup().await;
    let response = app
        .clone()
        .oneshot(request(
            Method::POST,
            "/chat",
            Some(json!({ "message": "hello", "receipt_document_ids": [] })),
            None,
            None,
        ))
        .await
        .expect("chat");
    assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    let body = json_body(response).await;
    assert_eq!(body["error"]["code"], json!("not_implemented"));
}
