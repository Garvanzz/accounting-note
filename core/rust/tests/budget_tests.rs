use accounting_core::budget;
use accounting_core::domain::{Budget, BudgetPeriod, BudgetStatus};
use accounting_core::domain::transaction::Transaction;

fn make_budget(limit_amount: i64, category_id: Option<&str>) -> Budget {
    Budget {
        id: "budget-1".into(),
        name: "Food".into(),
        category_id: category_id.map(str::to_string),
        limit_amount,
        currency: "CNY".into(),
        period: BudgetPeriod::Monthly,
        created_at: "2026-04-01T00:00:00Z".into(),
        deleted_at: None,
    }
}

fn make_expense(id: &str, account_id: &str, amount: i64, category_id: Option<&str>) -> Transaction {
    Transaction {
        id: id.into(),
        account_id: account_id.into(),
        to_account_id: None,
        amount: -amount, // negative = expense
        currency: "CNY".into(),
        category_id: category_id.map(str::to_string),
        note: None,
        transacted_at: "2026-04-05T00:00:00Z".into(),
        created_at: "2026-04-05T00:00:00Z".into(),
        deleted_at: None,
    }
}

#[test]
fn budget_should_mark_over_limit_when_spent_exceeds_limit() {
    let b = make_budget(5_000, None);
    let txns = vec![
        make_expense("t1", "acc-1", 3_000, None),
        make_expense("t2", "acc-1", 3_000, None),
    ];
    assert!(matches!(budget::evaluate(&b, &txns), BudgetStatus::OverLimit));
}

#[test]
fn budget_under_limit_when_spend_below_cap() {
    let b = make_budget(10_000, None);
    let txns = vec![make_expense("t1", "acc-1", 4_000, None)];
    assert!(matches!(budget::evaluate(&b, &txns), BudgetStatus::UnderLimit));
}

#[test]
fn budget_at_exact_limit_is_still_under() {
    let b = make_budget(5_000, None);
    let txns = vec![make_expense("t1", "acc-1", 5_000, None)];
    // spent == limit → not over
    assert!(matches!(budget::evaluate(&b, &txns), BudgetStatus::UnderLimit));
}

#[test]
fn total_spent_counts_only_expenses() {
    let txns = vec![
        make_expense("t1", "acc-1", 2_000, None),
        // income: amount positive
        Transaction {
            id: "t2".into(),
            account_id: "acc-1".into(),
            to_account_id: None,
            amount: 5_000,
            currency: "CNY".into(),
            category_id: None,
            note: None,
            transacted_at: "2026-04-05T00:00:00Z".into(),
            created_at: "2026-04-05T00:00:00Z".into(),
            deleted_at: None,
        },
    ];
    assert_eq!(budget::total_spent(None, &txns), 2_000);
}

#[test]
fn total_spent_filters_by_category() {
    let txns = vec![
        make_expense("t1", "acc-1", 1_000, Some("food")),
        make_expense("t2", "acc-1", 2_000, Some("transport")),
    ];
    assert_eq!(budget::total_spent(Some("food"), &txns), 1_000);
}

#[test]
fn remaining_is_negative_when_over_budget() {
    let b = make_budget(5_000, None);
    let txns = vec![make_expense("t1", "acc-1", 7_000, None)];
    let rem = budget::remaining(&b, &txns);
    assert_eq!(rem, -2_000);
}
