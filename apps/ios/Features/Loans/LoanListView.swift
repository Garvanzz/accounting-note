import SwiftUI

struct LoanListView: View {
    @EnvironmentObject var appState: AppState

    var body: some View {
        NavigationStack {
            List(appState.loans) { loan in
                LoanRow(loan: loan)
            }
            .navigationTitle("Loans")
        }
    }
}

struct LoanRow: View {
    let loan: LoanItem

    var progress: Double {
        guard loan.principal > 0 else { return 1 }
        return 1.0 - Double(loan.remainingPrincipal) / Double(loan.principal)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(loan.name).font(.headline)
            ProgressView(value: progress)
            HStack {
                Text("Remaining: \(loan.remainingPrincipal.asCurrency(loan.currency))")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Spacer()
                Text("\(String(format: "%.0f", progress * 100))% paid")
                    .font(.caption)
                    .foregroundStyle(.green)
            }
        }
        .padding(.vertical, 4)
    }
}

private extension Int64 {
    func asCurrency(_ code: String) -> String {
        let value = Double(self) / 100.0
        return value.formatted(.currency(code: code))
    }
}

#Preview {
    LoanListView().environmentObject(AppState())
}
