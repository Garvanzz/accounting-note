import SwiftUI

@main
struct AccountingApp: App {
    @StateObject private var appState = AppState()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(appState)
        }
    }
}

struct ContentView: View {
    @EnvironmentObject var appState: AppState

    var body: some View {
        TabView(selection: $appState.selectedTab) {
            HomeView()
                .tabItem { Label("Overview", systemImage: "house") }
                .tag(0)

            TransactionListView()
                .tabItem { Label("Transactions", systemImage: "list.bullet") }
                .tag(1)

            LoanListView()
                .tabItem { Label("Loans", systemImage: "creditcard") }
                .tag(2)

            BudgetView()
                .tabItem { Label("Budget", systemImage: "chart.bar") }
                .tag(3)

            AccountView()
                .tabItem { Label("Accounts", systemImage: "building.columns") }
                .tag(4)
        }
    }
}
