use serde::{Deserialize, Serialize};

/// A loan or installment plan.
/// `principal` is the original loan amount in minor units.
/// `annual_rate_bps` is the annual interest rate in basis points (1% = 100 bps).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loan {
    pub id: String,
    pub account_id: String,
    pub name: String,
    /// Original principal in minor units
    pub principal: i64,
    pub currency: String,
    /// Annual interest rate in basis points
    pub annual_rate_bps: u32,
    pub start_date: String,
    pub term_months: u32,
    pub created_at: String,
    pub paid_off_at: Option<String>,
}

/// A single repayment applied to a loan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoanPayment {
    pub id: String,
    pub loan_id: String,
    /// Total payment amount in minor units
    pub amount: i64,
    /// Portion of payment applied to principal
    pub principal_portion: i64,
    /// Portion of payment applied to interest
    pub interest_portion: i64,
    pub paid_at: String,
    pub created_at: String,
}

impl Loan {
    pub fn is_paid_off(&self) -> bool {
        self.paid_off_at.is_some()
    }

    /// Remaining principal after a list of payments.
    pub fn remaining_principal(&self, payments: &[LoanPayment]) -> i64 {
        let paid: i64 = payments
            .iter()
            .filter(|p| p.loan_id == self.id)
            .map(|p| p.principal_portion)
            .sum();
        self.principal - paid
    }
}
