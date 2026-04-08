use serde::{Deserialize, Serialize};

/// A financial transaction — income, expense, or transfer.
/// `amount` is positive for income, negative for expense (minor units).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub account_id: String,
    /// Set for transfers: the destination account
    pub to_account_id: Option<String>,
    /// Positive = income, negative = expense, in minor units
    pub amount: i64,
    pub currency: String,
    pub category_id: Option<String>,
    pub note: Option<String>,
    pub transacted_at: String,
    pub created_at: String,
    pub deleted_at: Option<String>,
}

impl Transaction {
    pub fn new_expense(id: impl Into<String>, account_id: impl Into<String>, amount: i64, currency: impl Into<String>) -> Self {
        assert!(amount > 0, "provide positive amount; sign is applied by ledger");
        Self {
            id: id.into(),
            account_id: account_id.into(),
            to_account_id: None,
            amount: -amount,
            currency: currency.into(),
            category_id: None,
            note: None,
            transacted_at: String::new(),
            created_at: String::new(),
            deleted_at: None,
        }
    }

    pub fn new_income(id: impl Into<String>, account_id: impl Into<String>, amount: i64, currency: impl Into<String>) -> Self {
        assert!(amount > 0, "amount must be positive");
        Self {
            id: id.into(),
            account_id: account_id.into(),
            to_account_id: None,
            amount,
            currency: currency.into(),
            category_id: None,
            note: None,
            transacted_at: String::new(),
            created_at: String::new(),
            deleted_at: None,
        }
    }

    pub fn is_transfer(&self) -> bool {
        self.to_account_id.is_some()
    }

    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}
