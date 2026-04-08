/// Budget rules: spend aggregation and over-limit detection.

use crate::domain::{Budget, BudgetStatus};
use crate::domain::transaction::Transaction;

/// Sum spending (negative transactions) for a category within a budget period.
///
/// `transactions` should already be filtered to the account(s) the user cares about.
/// Returns the total _absolute_ spend (always positive).
pub fn total_spent(category_id: Option<&str>, transactions: &[Transaction]) -> i64 {
    transactions
        .iter()
        .filter(|t| !t.is_deleted())
        .filter(|t| match category_id {
            Some(cid) => t.category_id.as_deref() == Some(cid),
            None => true, // no filter → all categories
        })
        .filter(|t| t.amount < 0) // expenses only
        .map(|t| -t.amount)       // convert to positive
        .sum()
}

/// Evaluate budget status against the given transactions.
pub fn evaluate(budget: &Budget, transactions: &[Transaction]) -> BudgetStatus {
    let spent = total_spent(budget.category_id.as_deref(), transactions);
    budget.status(spent)
}

/// Returns remaining budget amount (may be negative if over limit).
pub fn remaining(budget: &Budget, transactions: &[Transaction]) -> i64 {
    let spent = total_spent(budget.category_id.as_deref(), transactions);
    budget.remaining(spent)
}
