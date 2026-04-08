import SwiftUI

struct HomeView: View {
    @EnvironmentObject var appState: AppState

    var body: some View {
        NavigationStack {
            List {
                overviewSection
                recentTransactionsSection
                budgetAlertsSection
            }
            .navigationTitle("Overview")
            .toolbar {
                ToolbarItem(placement: .navigationBarTrailing) {
                    SyncStatusBadge()
                }
            }
            .onAppear { appState.loadSampleData() }
        }
    }

    // MARK: - Sections

    private var overviewSection: some View {
        Section("Net Worth") {
            HStack {
                Text("Total Balance")
                Spacer()
                Text(appState.totalBalance.formatted(.currency(code: "CNY")))
                    .bold()
            }
            HStack {
                Text("This Month Spent")
                Spacer()
                Text(appState.monthlySpent.formatted(.currency(code: "CNY")))
                    .foregroundStyle(.red)
            }
        }
    }

    private var recentTransactionsSection: some View {
        Section("Recent Transactions") {
            ForEach(appState.transactions.prefix(5)) { t in
                TransactionRow(transaction: t)
            }
        }
    }

    private var budgetAlertsSection: some View {
        Section("Budget Alerts") {
            let overBudget = appState.budgets.filter(\.isOverLimit)
            if overBudget.isEmpty {
                Text("All budgets on track").foregroundStyle(.secondary)
            } else {
                ForEach(overBudget) { b in
                    Label(b.name, systemImage: "exclamationmark.triangle")
                        .foregroundStyle(.orange)
                }
            }
        }
    }
}

// MARK: - Reusable row

struct TransactionRow: View {
    let transaction: TransactionItem
    var body: some View {
        HStack {
            VStack(alignment: .leading) {
                Text(transaction.note ?? "–").font(.subheadline)
                Text(transaction.transactedAt, style: .date).font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            Text(transaction.amount.formatted(.currency(code: transaction.currency)))
                .foregroundStyle(transaction.amount < 0 ? .red : .green)
        }
    }
}

private extension Int64 {
    func formatted(_ style: IntegerFormatStyle<Int64>.Currency) -> String {
        let value = Double(self) / 100.0  // minor → major unit
        return value.formatted(style)
    }
}

struct SyncStatusBadge: View {
    @EnvironmentObject var appState: AppState
    var body: some View {
        switch appState.syncStatus {
        case .idle:
            Image(systemName: "arrow.triangle.2.circlepath").foregroundStyle(.secondary)
        case .syncing:
            ProgressView().scaleEffect(0.7)
        case .success:
            Image(systemName: "checkmark.circle").foregroundStyle(.green)
        case .failure:
            Image(systemName: "xmark.circle").foregroundStyle(.red)
        }
    }
}

#Preview {
    HomeView().environmentObject(AppState())
}
