# Windows Client

WinUI 3 application for the personal accounting app on Windows.

## Requirements
- .NET 8+
- Windows App SDK 1.5+
- Windows 10 1809+ (recommended: Windows 11)

## Structure
```
AccountingApp/
  App.xaml / App.xaml.cs      - Application entry point
  MainWindow.xaml              - Shell window with navigation
  ViewModels/
    MainViewModel.cs           - Shell view model
  Views/
    HomeView.xaml              - Dashboard overview
    TransactionListView.xaml   - Transaction list
    LoanListView.xaml          - Loans and installments
    BudgetView.xaml            - Budget categories
    SyncStatusView.xaml        - Sync controls and status
  Storage/
    LocalStore.cs              - SQLite local persistence wrapper
AccountingApp.Tests/           - xUnit test project
```

## Build & Test
```bash
dotnet build apps/windows/AccountingApp/AccountingApp.csproj
dotnet test apps/windows/AccountingApp.Tests/AccountingApp.Tests.csproj
```
