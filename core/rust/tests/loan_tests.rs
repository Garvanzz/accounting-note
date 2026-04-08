use accounting_core::loan;
use accounting_core::domain::{Loan, LoanPayment};

fn make_loan(principal: i64, annual_rate_bps: u32, term_months: u32) -> Loan {
    Loan {
        id: "loan-1".into(),
        account_id: "acc-1".into(),
        name: "Test Loan".into(),
        principal,
        currency: "CNY".into(),
        annual_rate_bps,
        start_date: "2026-01-01".into(),
        term_months,
        created_at: "2026-01-01T00:00:00Z".into(),
        paid_off_at: None,
    }
}

fn make_payment(loan_id: &str, amount: i64, principal_portion: i64, interest_portion: i64) -> LoanPayment {
    LoanPayment {
        id: uuid::Uuid::new_v4().to_string(),
        loan_id: loan_id.into(),
        amount,
        principal_portion,
        interest_portion,
        paid_at: "2026-02-01T00:00:00Z".into(),
        created_at: "2026-02-01T00:00:00Z".into(),
    }
}

#[test]
fn repayment_should_reduce_remaining_principal() {
    let loan = make_loan(120_000, 0, 12); // 0% interest, 12k/month
    let payment = make_payment("loan-1", 10_000, 10_000, 0);
    let remaining = loan::remaining_principal(&loan, &[payment]);
    assert_eq!(remaining, 110_000);
}

#[test]
fn multiple_repayments_reduce_principal_cumulatively() {
    let loan = make_loan(60_000, 0, 6);
    let p1 = make_payment("loan-1", 10_000, 10_000, 0);
    let p2 = make_payment("loan-1", 10_000, 10_000, 0);
    let p3 = make_payment("loan-1", 10_000, 10_000, 0);
    assert_eq!(loan::remaining_principal(&loan, &[p1, p2, p3]), 30_000);
}

#[test]
fn fully_repaid_when_principal_reaches_zero() {
    let loan = make_loan(10_000, 0, 1);
    let payment = make_payment("loan-1", 10_000, 10_000, 0);
    assert!(loan::is_fully_repaid(&loan, &[payment]));
}

#[test]
fn not_fully_repaid_with_partial_payment() {
    let loan = make_loan(10_000, 0, 1);
    let payment = make_payment("loan-1", 5_000, 5_000, 0);
    assert!(!loan::is_fully_repaid(&loan, &[payment]));
}

#[test]
fn split_payment_zero_interest_goes_to_principal() {
    let (principal, interest) = loan::split_payment(10_000, 100_000, 0);
    assert_eq!(principal, 10_000);
    assert_eq!(interest, 0);
}

#[test]
fn split_payment_apportions_interest_correctly() {
    // 12% annual = 1% monthly. Remaining = 100,000. Interest = 1,000.
    let (principal, interest) = loan::split_payment(5_000, 100_000, 1_200);
    assert_eq!(interest, 1_000);
    assert_eq!(principal, 4_000);
}

#[test]
fn monthly_payment_zero_interest_is_principal_divided_by_term() {
    assert_eq!(loan::monthly_payment(120_000, 0, 12), 10_000);
}
