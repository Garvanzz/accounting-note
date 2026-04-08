import SwiftUI

struct SyncStatusView: View {
    @EnvironmentObject var appState: AppState

    var body: some View {
        NavigationStack {
            Form {
                Section("Sync Status") {
                    statusRow
                }
                Section("Last Synced") {
                    if let date = appState.lastSyncedAt {
                        Text(date, style: .relative)
                    } else {
                        Text("Never").foregroundStyle(.secondary)
                    }
                }
                Section {
                    Button("Sync Now") {
                        appState.triggerSync()
                    }
                    .disabled(isSyncing)
                }
            }
            .navigationTitle("Sync")
        }
    }

    private var isSyncing: Bool {
        if case .syncing = appState.syncStatus { return true }
        return false
    }

    @ViewBuilder
    private var statusRow: some View {
        switch appState.syncStatus {
        case .idle:
            Label("Ready", systemImage: "arrow.triangle.2.circlepath")
                .foregroundStyle(.secondary)
        case .syncing:
            HStack {
                ProgressView()
                Text("Syncing…").foregroundStyle(.secondary)
            }
        case .success(let date):
            Label("Synced at \(date.formatted(date: .omitted, time: .shortened))",
                  systemImage: "checkmark.circle")
                .foregroundStyle(.green)
        case .failure(let msg):
            Label(msg, systemImage: "xmark.circle")
                .foregroundStyle(.red)
        }
    }
}

#Preview {
    SyncStatusView().environmentObject(AppState())
}
