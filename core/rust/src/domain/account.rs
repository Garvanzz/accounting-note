use serde::{Deserialize, Serialize};

/// A financial account (cash, bank, credit card, etc.).
/// Amounts are stored in minor currency units (e.g. fen for CNY).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    /// ISO 4217 currency code, e.g. "CNY"
    pub currency: String,
    /// Opening balance in minor units
    pub initial_balance: i64,
    pub note: Option<String>,
    pub created_at: String,
    pub deleted_at: Option<String>,
}

impl Account {
    pub fn new(id: impl Into<String>, name: impl Into<String>, currency: impl Into<String>, initial_balance: i64) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            currency: currency.into(),
            initial_balance,
            note: None,
            created_at: String::new(),
            deleted_at: None,
        }
    }

    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}
