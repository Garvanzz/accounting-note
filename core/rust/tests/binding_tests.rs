/// Tests for the FFI surface exposed to Swift and Windows clients.
/// These run as ordinary Rust tests (no actual foreign runtime needed).

use accounting_core::ffi::*;

// ─── validate_amount ─────────────────────────────────────────────────────────

#[test]
fn core_should_expose_transaction_validation_to_bindings() {
    // Positive amount → valid
    assert_eq!(core_validate_amount(500), 1);
    // Negative amount → valid (expenses are negative in the domain)
    assert_eq!(core_validate_amount(-200), 1);
}

#[test]
fn core_validation_rejects_zero_amount() {
    assert_eq!(core_validate_amount(0), 0);
}

// ─── apply_transfer ──────────────────────────────────────────────────────────

#[test]
fn core_apply_transfer_returns_correct_balances() {
    let mut out_source: i64 = 0;
    let mut out_target: i64 = 0;
    let rc = core_apply_transfer(
        10_000, 5_000, 3_000,
        &mut out_source as *mut i64 as *mut _,
        &mut out_target as *mut i64 as *mut _,
    );
    assert_eq!(rc, 0);
    assert_eq!(out_source, 7_000);
    assert_eq!(out_target, 8_000);
}

#[test]
fn core_apply_transfer_fails_for_zero_amount() {
    let mut out_source: i64 = 0;
    let mut out_target: i64 = 0;
    let rc = core_apply_transfer(
        10_000, 5_000, 0,
        &mut out_source as *mut i64 as *mut _,
        &mut out_target as *mut i64 as *mut _,
    );
    assert_eq!(rc, -1);
}

// ─── monthly_payment ─────────────────────────────────────────────────────────

#[test]
fn core_monthly_payment_zero_interest() {
    let payment = core_monthly_payment(120_000, 0, 12);
    assert_eq!(payment, 10_000);
}

#[test]
fn core_monthly_payment_returns_minus_one_for_zero_term() {
    let payment = core_monthly_payment(100_000, 0, 0);
    assert_eq!(payment, -1);
}
