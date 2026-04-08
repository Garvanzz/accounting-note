import SwiftUI

struct TransactionEditorView: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.dismiss) private var dismiss

    @State private var amountText = ""
    @State private var note = ""
    @State private var isExpense = true
    @State private var selectedAccountId = ""
    @State private var errorMessage: String? = nil

    var body: some View {
        NavigationStack {
            Form {
                Section("Amount") {
                    Picker("Type", selection: $isExpense) {
                        Text("Expense").tag(true)
                        Text("Income").tag(false)
                    }
                    .pickerStyle(.segmented)

                    TextField("0.00", text: $amountText)
                        .keyboardType(.decimalPad)
                }

                Section("Account") {
                    Picker("Account", selection: $selectedAccountId) {
                        ForEach(appState.accounts) { a in
                            Text(a.name).tag(a.id)
                        }
                    }
                }

                Section("Note") {
                    TextField("Optional note", text: $note)
                }

                if let err = errorMessage {
                    Section {
                        Text(err).foregroundStyle(.red)
                    }
                }
            }
            .navigationTitle("New Transaction")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { save() }
                }
            }
        }
    }

    private func save() {
        guard let value = Double(amountText), value > 0 else {
            errorMessage = "Enter a valid positive amount."
            return
        }
        // Persist via Rust core FFI (placeholder)
        dismiss()
    }
}

#Preview {
    TransactionEditorView().environmentObject(AppState())
}
