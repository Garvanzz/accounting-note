import SwiftUI

struct AccountView: View {
    @EnvironmentObject var appState: AppState

    var body: some View {
        NavigationStack {
            List(appState.accounts) { acc in
                HStack {
                    VStack(alignment: .leading) {
                        Text(acc.name).font(.headline)
                        Text(acc.currency).font(.caption).foregroundStyle(.secondary)
                    }
                    Spacer()
                    Text((Double(acc.balance) / 100.0).formatted(.currency(code: acc.currency)))
                        .font(.subheadline)
                        .foregroundStyle(acc.balance >= 0 ? .primary : .red)
                }
            }
            .navigationTitle("Accounts")
        }
    }
}

#Preview {
    AccountView().environmentObject(AppState())
}
