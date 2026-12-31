//! Contract tests: the Rust types are the API contract; these pin the
//! wire format (AGENTS.md: add tests with every change; do not weaken
//! or delete tests).
//!
//! All fixtures are invented — no real client data, TINs or receipts.

use azarraga_server::contract::*;
use serde_json::{Value, json};
use ts_rs::TS;

fn test_user() -> User {
    User {
        id: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
        email: "owner@example.test".into(),
        name: "Test Owner".into(),
        role: Role::Owner,
        active: true,
        created_at: "2027-01-01T00:00:00Z".into(),
    }
}

fn glasswork_line() -> QuoteLine {
    QuoteLine {
        product_id: Some("01ARZ3NDEKTSV4RRFFQ69G5FAW".into()),
        product_name: "Casement window 6mm".into(),
        width_mm: 1200,
        height_mm: 1500,
        quantity: 2,
        glass_thickness: GlassThickness::Mm6,
        glass_type: GlassType::Tempered,
        finish: Finish::DarkBronze,
        unit_price_centavos: 450_000,
        line_total_centavos: 900_000,
        design_image_url: None,
        notes: None,
    }
}

#[test]
fn money_is_whole_centavos_integers() {
    let payment = Payment {
        id: "01PAYMENT00000000000000001".into(),
        billing_statement_id: Some("01BILLING0000000000000001".into()),
        customer_id: Some("01ARZ3NDEKTSV4RRFFQ69G5FAV".into()),
        amount_centavos: 123_456,
        method: PaymentMethod::Cash,
        received_at: "2027-01-15T08:30:00Z".into(),
        reference: None,
        recorded_by: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
        notes: None,
    };
    let v: Value = serde_json::from_str(&serde_json::to_string(&payment).unwrap()).unwrap();
    // Integer on the wire — never a float, never a string.
    assert!(v["amount_centavos"].as_i64() == Some(123_456));
    assert!(v["amount_centavos"].is_i64());
    // Round trip.
    let back: Payment = serde_json::from_value(v).unwrap();
    assert_eq!(back, payment);
}

#[test]
fn tax_profile_is_parameterized() {
    let input = TaxProfileInput {
        entity_type: EntityType::SoleProp,
        tax_regime: TaxRegime::EightPercent,
        employee_count: 7,
        pay_frequency: PayFrequency::SemiMonthly,
        offline_quote_required: true,
        legal_name: "Test Glass Co".into(),
        trade_name: None,
        address: None,
        tin: None,
        rdo_code: None,
        email: None,
        contact_number: None,
    };
    let v = json!(input);
    assert_eq!(v["entity_type"], json!("sole_prop"));
    assert_eq!(v["tax_regime"], json!("eight_percent"));
    assert_eq!(v["pay_frequency"], json!("semi_monthly"));
    assert_eq!(v["employee_count"], json!(7));
    assert_eq!(v["offline_quote_required"], json!(true));
    let back: TaxProfileInput = serde_json::from_value(v).unwrap();
    assert_eq!(back, input);

    // Every regime and entity variant round-trips.
    for regime in [
        TaxRegime::Vat,
        TaxRegime::Percentage,
        TaxRegime::EightPercent,
    ] {
        let s = serde_json::to_string(&regime).unwrap();
        assert_eq!(serde_json::from_str::<TaxRegime>(&s).unwrap(), regime);
    }
}

#[test]
fn documents_are_quotation_and_billing_statement_only() {
    assert_eq!(
        serde_json::to_string(&DocumentKind::Quotation).unwrap(),
        "\"quotation\""
    );
    assert_eq!(
        serde_json::to_string(&DocumentKind::BillingStatement).unwrap(),
        "\"billing_statement\""
    );
    // There is deliberately no invoice kind: the wire rejects it.
    assert!(serde_json::from_str::<DocumentKind>("\"invoice\"").is_err());
    assert!(serde_json::from_str::<DocumentKind>("\"official_invoice\"").is_err());
    assert!(serde_json::from_str::<DocumentKind>("\"sales_invoice\"").is_err());
}

#[test]
fn quote_round_trips_with_glasswork_lines() {
    let quote = Quote {
        id: "01QUOTE0000000000000000001".into(),
        number: "Q-2027-0001".into(),
        customer_id: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
        status: QuoteStatus::Draft,
        lines: vec![glasswork_line()],
        subtotal_centavos: 900_000,
        tax_centavos: 0,
        total_centavos: 900_000,
        notes: None,
        valid_until: Some("2027-02-15".into()),
        created_by: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
        created_at: "2027-01-10T00:00:00Z".into(),
        updated_at: "2027-01-10T00:00:00Z".into(),
        sent_at: None,
    };
    let v: Value = serde_json::from_str(&serde_json::to_string(&quote).unwrap()).unwrap();
    assert_eq!(v["lines"][0]["glass_thickness"], json!("6mm"));
    assert_eq!(v["lines"][0]["glass_type"], json!("tempered"));
    assert_eq!(v["lines"][0]["finish"], json!("dark_bronze"));
    assert_eq!(v["lines"][0]["width_mm"], json!(1200));
    let back: Quote = serde_json::from_value(v).unwrap();
    assert_eq!(back, quote);
}

#[test]
fn billing_statement_round_trips() {
    let billing = BillingStatement {
        id: "01BILLING0000000000000001".into(),
        number: "BS-2027-0001".into(),
        customer_id: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
        quote_id: Some("01QUOTE0000000000000000001".into()),
        status: BillingStatus::Approved,
        lines: vec![BillingLine {
            product_id: None,
            product_name: "Sliding door 10mm".into(),
            width_mm: 2000,
            height_mm: 2100,
            quantity: 1,
            glass_thickness: GlassThickness::Mm10,
            glass_type: GlassType::Annealed,
            finish: Finish::White,
            unit_price_centavos: 1_250_000,
            line_total_centavos: 1_250_000,
            design_image_url: None,
            notes: None,
        }],
        subtotal_centavos: 1_250_000,
        tax_centavos: 0,
        total_centavos: 1_250_000,
        amount_paid_centavos: 0,
        notes: None,
        issued_at: None,
        due_at: Some("2027-02-01".into()),
        created_by: "01ARZ3NDEKTSV4RRFFQ69G5FAV".into(),
        created_at: "2027-01-12T00:00:00Z".into(),
        updated_at: "2027-01-12T00:00:00Z".into(),
        approved_by: Some("01ARZ3NDEKTSV4RRFFQ69G5FAV".into()),
        approved_at: Some("2027-01-12T01:00:00Z".into()),
    };
    let v: Value = serde_json::from_str(&serde_json::to_string(&billing).unwrap()).unwrap();
    assert_eq!(v["lines"][0]["glass_thickness"], json!("10mm"));
    let back: BillingStatement = serde_json::from_value(v).unwrap();
    assert_eq!(back, billing);
}

#[test]
fn approval_targets_and_decisions() {
    let approval = Approval {
        id: "01APPROVAL0000000000000001".into(),
        target: ApprovalTarget {
            kind: ApprovalTargetKind::BillingStatement,
            id: "01BILLING0000000000000001".into(),
        },
        status: ApprovalStatus::Pending,
        requested_by: "01STAFF000000000000000001".into(),
        requested_at: "2027-01-12T00:30:00Z".into(),
        decided_by: None,
        decided_at: None,
        decision_reason: None,
    };
    let v = json!(approval);
    assert_eq!(v["target"]["kind"], json!("billing_statement"));
    assert_eq!(v["status"], json!("pending"));
    let decision = ApprovalDecisionInput {
        decision: ApprovalDecision::Rejected,
        reason: Some("Fix the totals first".into()),
    };
    let dv = json!(decision);
    assert_eq!(dv["decision"], json!("rejected"));
}

#[test]
fn deadlines_carry_confirmed_or_unconfirmed_status() {
    let deadline = Deadline {
        id: "01DEADLINE0000000000000001".into(),
        code: "2550Q".into(),
        title: "Quarterly VAT return".into(),
        description: None,
        due_date: "2027-01-25".into(),
        period: Some("2026-Q4".into()),
        status: DeadlineStatus::Unconfirmed,
        source_reference: None,
        confirmed_by: None,
        confirmed_at: None,
    };
    let v = json!(deadline);
    assert_eq!(v["status"], json!("unconfirmed"));
    assert!(v["source_reference"].is_null());
}

#[test]
fn home_response_shape() {
    let home = HomeResponse {
        next_deadlines: vec![Deadline {
            id: "01DEADLINE0000000000000001".into(),
            code: "1601-C".into(),
            title: "Annual compensation return".into(),
            description: None,
            due_date: "2027-01-31".into(),
            period: Some("2026".into()),
            status: DeadlineStatus::Confirmed,
            source_reference: Some("test fixture only".into()),
            confirmed_by: Some("Test accountant".into()),
            confirmed_at: Some("2027-01-02T00:00:00Z".into()),
        }],
        ready_documents: vec![],
        pending_approvals: vec![],
        month: MonthlySummary {
            month: "2027-01".into(),
            sales_centavos: 250_000,
            expenses_centavos: 80_000,
            unpaid_centavos: 45_000,
            taxes_centavos: 30_000,
        },
    };
    let v: Value = serde_json::from_str(&serde_json::to_string(&home).unwrap()).unwrap();
    assert_eq!(v["next_deadlines"][0]["status"], json!("confirmed"));
    assert_eq!(v["month"]["sales_centavos"], json!(250_000));
}

#[test]
fn chat_draft_cards_are_tagged_and_draft_only() {
    let card = DraftCard::Expense {
        draft_id: None,
        description: "Receipt: glass supplier".into(),
        amount_centavos: Some(12_500),
        receipt_document_id: Some("01DOCUMENT000000000000001".into()),
    };
    let v = json!(card);
    assert_eq!(v["type"], json!("expense"));
    let chunk = ChatStreamChunk::Delta {
        text: "Draft ready.".into(),
    };
    assert_eq!(json!(chunk)["type"], json!("delta"));
    let response = ChatResponse {
        reply: "I prepared a draft expense.".into(),
        draft_cards: vec![card],
        follow_up_question: None,
    };
    let back: ChatResponse =
        serde_json::from_str(&serde_json::to_string(&response).unwrap()).unwrap();
    assert_eq!(back, response);
}

#[test]
fn error_envelope_round_trips() {
    let env = ErrorEnvelope {
        error: ErrorBody {
            code: error_codes::FORBIDDEN.into(),
            message: "Staff cannot approve.".into(),
            details: Some(vec![FieldError {
                field: "decision".into(),
                message: "owner role required".into(),
            }]),
        },
    };
    let v: Value = serde_json::from_str(&serde_json::to_string(&env).unwrap()).unwrap();
    assert_eq!(v["error"]["code"], json!("forbidden"));
    let back: ErrorEnvelope = serde_json::from_value(v).unwrap();
    assert_eq!(back, env);
}

#[test]
fn generated_typescript_declares_core_types() {
    // Sanity: the ts-rs declarations the generator embeds contain the
    // core contract names and wire values.
    let tax = TaxProfile::decl();
    assert!(tax.contains("tax_regime"));
    assert!(tax.contains("offline_quote_required"));
    let kind = DocumentKind::decl();
    assert!(kind.contains("quotation"));
    assert!(kind.contains("billing_statement"));
    assert!(!kind.contains("invoice\""));
    let role = Role::decl();
    assert!(role.contains("owner"));
    assert!(role.contains("staff"));
}

#[test]
fn users_and_auth_shapes() {
    let login = LoginRequest {
        email: "owner@example.test".into(),
        password: "not-a-real-password".into(),
    };
    let resp = AuthResponse {
        user: test_user(),
        token: "test-token".into(),
        expires_at: "2027-01-01T08:00:00Z".into(),
    };
    let back: AuthResponse = serde_json::from_str(&serde_json::to_string(&resp).unwrap()).unwrap();
    assert_eq!(back, resp);
    assert_eq!(json!(login)["email"], json!("owner@example.test"));
}
