# Changelog

All notable changes to this project will be documented in this file.

---

## [Unreleased]

---

## v0.1.0 — 2026-04-08

### Added

#### Core (Rust)
- Domain model structs: `Account`, `Transaction`, `Loan`, `LoanPayment`, `Budget`, `SyncRecord`
- Ledger rules: `apply_transfer`, `apply_transaction`, `compute_balance`, `validate_amount`
- Loan rules: `monthly_payment`, `split_payment`, `remaining_principal`, `is_fully_repaid`
- Budget rules: `total_spent`, `evaluate`, `remaining`
- SQLite storage layer: schema DDL, `repository` CRUD for all entities +  sync records
- C FFI surface: `core_validate_amount`, `core_apply_transfer`, `core_monthly_payment`

#### Server (Rust / actix-web)
- `POST /sync/push` — accept client change records
- `GET  /sync/pull` — return server records newer than cursor
- `POST /sync/resolve` — apply conflict resolutions
- `GET  /backup/export` — full entity snapshot
- `POST /backup/import` — restore from snapshot
- OpenAPI 3.0 specification in `shared/contracts/sync.openapi.json`

#### iOS (SwiftUI)
- `AppState` — observable application state with sample data loader
- `HomeView` — overview with balance summary, budget alerts, recent transactions
- `TransactionListView` + `TransactionEditorView` — list and add transactions
- `LoanListView` — loan progress visualisation
- `BudgetView` — spend vs limit with over-limit indicator
- `AccountView` — account balance list
- `SyncStatusView` — manual sync trigger + status display
- `LocalStore.swift` — SQLite wrapper (WAL mode, FK enforcement)
- XCTest suite covering AppState, budget model, loan model, sync lifecycle

#### Windows (WinUI 3 / C#)
- `MainViewModel` — MVVM view model with sample data, `TriggerSyncAsync`
- `DomainModels` — C# record types mirroring Rust domain
- XAML views: `HomeView`, `TransactionListView`, `LoanListView`,
  `BudgetView`, `AccountsView`, `SyncStatusView`
- `NavigationView`-based shell in `MainWindow`
- `LocalStore.cs` — SQLite wrapper via Microsoft.Data.Sqlite
- xUnit test suite covering `MainViewModel`, `BudgetItem`, sync state

#### FFI Bindings
- `core/rust/bindings/swift/AccountingCore.{h,swift}` — Swift wrapper
- `core/rust/bindings/windows/AccountingCore.cs` — C# P/Invoke wrapper

#### End-to-End Tests
- Sync round-trip test (push → pull)
- Conflict detection + resolution test
- Backup export → import round-trip test
