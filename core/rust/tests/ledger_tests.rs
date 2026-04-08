use accounting_core::ledger;

#[test]
fn transfer_should_decrease_source_and_increase_target() {
    let (new_source, new_target) = ledger::apply_transfer(10_000, 5_000, 3_000).unwrap();
    assert_eq!(new_source, 7_000);
    assert_eq!(new_target, 8_000);
}

#[test]
fn transfer_full_balance_leaves_source_at_zero() {
    let (new_source, new_target) = ledger::apply_transfer(5_000, 0, 5_000).unwrap();
    assert_eq!(new_source, 0);
    assert_eq!(new_target, 5_000);
}

#[test]
fn transfer_zero_amount_returns_error() {
    let result = ledger::apply_transfer(1_000, 2_000, 0);
    assert!(result.is_err());
}

#[test]
fn transfer_negative_amount_returns_error() {
    let result = ledger::apply_transfer(1_000, 2_000, -500);
    assert!(result.is_err());
}

#[test]
fn compute_balance_sums_signed_amounts() {
    // initial 10k, expense 2k, income 5k → 13k
    let balance = ledger::compute_balance(10_000, &[-2_000, 5_000]);
    assert_eq!(balance, 13_000);
}

#[test]
fn apply_transaction_adds_signed_amount() {
    assert_eq!(ledger::apply_transaction(1_000, -300), 700);
    assert_eq!(ledger::apply_transaction(1_000,  500), 1_500);
}

#[test]
fn validate_amount_rejects_zero() {
    assert!(ledger::validate_amount(0).is_err());
}

#[test]
fn validate_amount_accepts_nonzero() {
    assert!(ledger::validate_amount(1).is_ok());
    assert!(ledger::validate_amount(-1).is_ok());
}
