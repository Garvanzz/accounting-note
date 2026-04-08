import SwiftUI

struct BudgetView: View {
    @EnvironmentObject var appState: AppState

    var body: some View {
        NavigationStack {
            List(appState.budgets) { b in
                BudgetRow(budget: b)
            }
            .navigationTitle("Budgets")
        }
    }
}

struct BudgetRow: View {
    let budget: BudgetItem

    var progress: Double {
        guard budget.limitAmount > 0 else { return 0 }
        return min(Double(budget.spentAmount) / Double(budget.limitAmount), 1.0)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(budget.name).font(.headline)
                Spacer()
                if budget.isOverLimit {
                    Label("Over limit", systemImage: "exclamationmark.triangle")
                        .font(.caption)
                        .foregroundStyle(.orange)
                }
            }
            ProgressView(value: progress)
                .tint(budget.isOverLimit ? .red : .blue)
            HStack {
                Text("Spent: \(budget.spentAmount.asCurrency(budget.currency))")
                Spacer()
                Text("Limit: \(budget.limitAmount.asCurrency(budget.currency))")
            }
            .font(.caption)
            .foregroundStyle(.secondary)
        }
        .padding(.vertical, 4)
    }
}

private extension Int64 {
    func asCurrency(_ code: String) -> String {
        (Double(self) / 100.0).formatted(.currency(code: code))
    }
}

#Preview {
    BudgetView().environmentObject(AppState())
}
