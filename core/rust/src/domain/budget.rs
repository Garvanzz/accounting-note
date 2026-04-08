use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetPeriod {
    Monthly,
    Weekly,
    Yearly,
    Custom { start: String, end: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetStatus {
    UnderLimit,
    OverLimit,
}

/// A spending budget for a category over a time period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub id: String,
    pub name: String,
    pub category_id: Option<String>,
    /// Spending limit in minor units
    pub limit_amount: i64,
    pub currency: String,
    pub period: BudgetPeriod,
    pub created_at: String,
    pub deleted_at: Option<String>,
}

impl Budget {
    pub fn status(&self, spent: i64) -> BudgetStatus {
        if spent > self.limit_amount {
            BudgetStatus::OverLimit
        } else {
            BudgetStatus::UnderLimit
        }
    }

    pub fn is_over_limit(&self, spent: i64) -> bool {
        matches!(self.status(spent), BudgetStatus::OverLimit)
    }

    pub fn remaining(&self, spent: i64) -> i64 {
        self.limit_amount - spent
    }

    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}
