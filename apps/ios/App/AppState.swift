import SwiftUI
import Combine

// MARK: - Domain value types (mirrors Rust domain models)

struct AccountSummary: Identifiable {
    let id: String
    let name: String
    let currency: String
    let balance: Int64   // minor units
}

struct TransactionItem: Identifiable {
    let id: String
    let accountId: String
    let amount: Int64
    let currency: String
    let categoryId: String?
    let note: String?
    let transactedAt: Date
}

struct LoanItem: Identifiable {
    let id: String
    let name: String
    let principal: Int64
    let remainingPrincipal: Int64
    let currency: String
    let termMonths: Int
}

struct BudgetItem: Identifiable {
    let id: String
    let name: String
    let limitAmount: Int64
    let spentAmount: Int64
    let currency: String

    var isOverLimit: Bool { spentAmount > limitAmount }
    var remaining: Int64 { limitAmount - spentAmount }
}

// MARK: - App state

@MainActor
final class AppState: ObservableObject {
    @Published var selectedTab: Int = 0
    @Published var accounts: [AccountSummary] = []
    @Published var transactions: [TransactionItem] = []
    @Published var loans: [LoanItem] = []
    @Published var budgets: [BudgetItem] = []
    @Published var syncStatus: SyncStatus = .idle
    @Published var lastSyncedAt: Date? = nil

    enum SyncStatus {
        case idle
        case syncing
        case success(Date)
        case failure(String)
    }

    var totalBalance: Int64 {
        accounts.reduce(0) { $0 + $1.balance }
    }

    var monthlySpent: Int64 {
        transactions
            .filter { $0.amount < 0 }
            .reduce(0) { $0 + (-$1.amount) }
    }

    // MARK: - Intent actions (delegate to Rust core via FFI in production)

    func loadSampleData() {
        accounts = [
            AccountSummary(id: "acc-1", name: "Cash",        currency: "CNY", balance: 50_000),
            AccountSummary(id: "acc-2", name: "Bank Card",   currency: "CNY", balance: 120_000),
        ]
        let now = Date()
        transactions = [
            TransactionItem(id: "t1", accountId: "acc-1", amount: -3_000, currency: "CNY",
                            categoryId: "food", note: "Grocery", transactedAt: now),
            TransactionItem(id: "t2", accountId: "acc-2", amount: 100_000, currency: "CNY",
                            categoryId: nil,    note: "Salary",  transactedAt: now),
        ]
        loans = [
            LoanItem(id: "l1", name: "Car Loan", principal: 200_000,
                     remainingPrincipal: 150_000, currency: "CNY", termMonths: 36),
        ]
        budgets = [
            BudgetItem(id: "b1", name: "Food", limitAmount: 10_000, spentAmount: 3_000, currency: "CNY"),
        ]
    }

    func triggerSync() {
        syncStatus = .syncing
        // Real implementation calls the sync REST API via URLSession
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            self?.syncStatus = .success(Date())
            self?.lastSyncedAt = Date()
        }
    }
}
