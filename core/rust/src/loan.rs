/// Loan rules: amortisation and repayment accounting.

use crate::domain::{Loan, LoanPayment};

/// Calculate the monthly payment for a loan using the standard annuity formula.
/// Returns 0 if there is no interest (rate_bps == 0).
///
/// All amounts in minor currency units.
pub fn monthly_payment(principal: i64, annual_rate_bps: u32, term_months: u32) -> i64 {
    if annual_rate_bps == 0 || term_months == 0 {
        return principal / term_months.max(1) as i64;
    }
    let r = annual_rate_bps as f64 / 12.0 / 10_000.0; // monthly rate as decimal
    let n = term_months as f64;
    let factor = r * (1.0 + r).powf(n) / ((1.0 + r).powf(n) - 1.0);
    (principal as f64 * factor).round() as i64
}

/// Split a payment into principal and interest portions given the current
/// remaining principal and monthly interest rate (in basis points per year).
///
/// Returns `(principal_portion, interest_portion)`.
pub fn split_payment(payment: i64, remaining_principal: i64, annual_rate_bps: u32) -> (i64, i64) {
    if annual_rate_bps == 0 {
        return (payment, 0);
    }
    let monthly_rate = annual_rate_bps as f64 / 12.0 / 10_000.0;
    let interest = (remaining_principal as f64 * monthly_rate).round() as i64;
    let interest = interest.min(payment); // interest never exceeds payment
    let principal_portion = payment - interest;
    (principal_portion, interest)
}

/// Remaining principal after applying a list of payments.
pub fn remaining_principal(loan: &Loan, payments: &[LoanPayment]) -> i64 {
    loan.remaining_principal(payments)
}

/// Returns true when all principal has been repaid.
pub fn is_fully_repaid(loan: &Loan, payments: &[LoanPayment]) -> bool {
    remaining_principal(loan, payments) <= 0
}
