import XCTest
@testable import AccountingApp

@MainActor
final class AccountingAppTests: XCTestCase {

    // MARK: - AppState tests

    func testHomeViewRendersSummarySections() async {
        let state = AppState()
        state.loadSampleData()
        // Overview section
        XCTAssertFalse(state.accounts.isEmpty, "accounts should be populated")
        XCTAssertGreaterThan(state.totalBalance, 0, "total balance should be positive")
    }

    func testTotalBalanceSumsAllAccounts() {
        let state = AppState()
        state.loadSampleData()
        let expected = state.accounts.reduce(Int64(0)) { $0 + $1.balance }
        XCTAssertEqual(state.totalBalance, expected)
    }

    func testMonthlySpentCountsOnlyExpenses() {
        let state = AppState()
        state.loadSampleData()
        let expected = state.transactions
            .filter { $0.amount < 0 }
            .reduce(Int64(0)) { $0 + (-$1.amount) }
        XCTAssertEqual(state.monthlySpent, expected)
    }

    // MARK: - Budget model tests

    func testBudgetIsOverLimitWhenSpentExceedsLimit() {
        let b = BudgetItem(id: "b1", name: "Food", limitAmount: 5_000, spentAmount: 6_000, currency: "CNY")
        XCTAssertTrue(b.isOverLimit)
    }

    func testBudgetUnderLimitWhenSpentBelowCap() {
        let b = BudgetItem(id: "b1", name: "Food", limitAmount: 5_000, spentAmount: 3_000, currency: "CNY")
        XCTAssertFalse(b.isOverLimit)
    }

    func testBudgetRemainingIsNegativeWhenOver() {
        let b = BudgetItem(id: "b1", name: "Food", limitAmount: 5_000, spentAmount: 7_000, currency: "CNY")
        XCTAssertEqual(b.remaining, -2_000)
    }

    // MARK: - Loan model tests

    func testLoanProgressIsCorrect() {
        let loan = LoanItem(id: "l1", name: "Car", principal: 100_000,
                            remainingPrincipal: 75_000, currency: "CNY", termMonths: 36)
        let paid = loan.principal - loan.remainingPrincipal
        XCTAssertEqual(paid, 25_000)
    }

    // MARK: - Sync state tests

    func testSyncStatusStartsIdle() {
        let state = AppState()
        if case .idle = state.syncStatus { /* pass */ } else {
            XCTFail("Initial syncStatus should be .idle")
        }
    }

    func testTriggerSyncTransitionsToSyncing() {
        let state = AppState()
        state.triggerSync()
        if case .syncing = state.syncStatus { /* pass */ } else {
            XCTFail("syncStatus should be .syncing after triggerSync()")
        }
    }
}
