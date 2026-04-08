/// Ledger rules: balance computation and transfer logic.

/// Apply a transfer between two accounts.
/// Returns `(new_source_balance, new_target_balance)`.
///
/// # Errors
/// Returns `Err` if `amount` is not positive.
pub fn apply_transfer(source: i64, target: i64, amount: i64) -> Result<(i64, i64), String> {
    if amount <= 0 {
        return Err(format!("transfer amount must be positive, got {amount}"));
    }
    Ok((source - amount, target + amount))
}

/// Apply a single transaction (income or expense) to a balance.
/// `amount` is signed: positive = income, negative = expense.
pub fn apply_transaction(balance: i64, amount: i64) -> i64 {
    balance + amount
}

/// Compute the running balance of an account given an initial balance
/// and an ordered list of signed transaction amounts.
pub fn compute_balance(initial: i64, amounts: &[i64]) -> i64 {
    amounts.iter().fold(initial, |acc, &a| acc + a)
}

/// Validate that an amount value is non-zero.
pub fn validate_amount(amount: i64) -> Result<(), String> {
    if amount == 0 {
        Err("amount must be non-zero".into())
    } else {
        Ok(())
    }
}
