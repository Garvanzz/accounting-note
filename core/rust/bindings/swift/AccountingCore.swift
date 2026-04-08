/// Swift wrapper around the Rust accounting core C FFI.
/// Links against the compiled `libaccounting_core` static library.

import Foundation

public enum CoreError: Error {
    case invalidAmount
    case transferFailed(String)
    case unknown(String)
}

/// Namespace for Rust core calls.
public enum AccountingCore {

    /// Validate that `amount != 0`.
    public static func validateAmount(_ amount: Int64) throws {
        guard core_validate_amount(amount) != 0 else {
            throw CoreError.invalidAmount
        }
    }

    /// Apply a transfer between two accounts.
    /// Returns `(newSource, newTarget)` balances in minor units.
    public static func applyTransfer(source: Int64, target: Int64, amount: Int64) throws -> (Int64, Int64) {
        var newSource: Int64 = 0
        var newTarget: Int64 = 0
        let rc = core_apply_transfer(source, target, amount, &newSource, &newTarget)
        guard rc == 0 else {
            let msg = core_last_error().map { String(cString: $0) } ?? "unknown error"
            throw CoreError.transferFailed(msg)
        }
        return (newSource, newTarget)
    }

    /// Calculate the monthly instalment payment.
    public static func monthlyPayment(principal: Int64, annualRateBps: UInt32, termMonths: UInt32) -> Int64 {
        core_monthly_payment(principal, annualRateBps, termMonths)
    }
}
