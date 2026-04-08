import SwiftUI

struct TransactionListView: View {
    @EnvironmentObject var appState: AppState
    @State private var showEditor = false

    var body: some View {
        NavigationStack {
            List {
                ForEach(appState.transactions) { t in
                    TransactionRow(transaction: t)
                }
            }
            .navigationTitle("Transactions")
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button { showEditor = true } label: {
                        Label("Add", systemImage: "plus")
                    }
                }
            }
            .sheet(isPresented: $showEditor) {
                TransactionEditorView()
            }
        }
    }
}

#Preview {
    TransactionListView().environmentObject(AppState())
}
