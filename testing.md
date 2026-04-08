# Testing Guide

## Rust core + server

```bash
# Unit tests: domain rules, storage, FFI bindings
cd core/rust && cargo test

# Server API tests
cd server && cargo test

# E2E sync/conflict/backup tests (workspace root)
cargo test --tests -p accounting-e2e
```

## iOS

```bash
xcodebuild test \
  -project apps/ios/AccountingApp.xcodeproj \
  -scheme AccountingApp \
  -destination 'platform=iOS Simulator,name=iPhone 15'
```

## Windows

```bash
dotnet test apps/windows/AccountingApp.Tests/AccountingApp.Tests.csproj
```

## All at once

```bash
cd core/rust && cargo test && \
cd ../../server && cargo test && \
cd ../.. && cargo test --tests -p accounting-e2e
```

---

## Test inventory

| Layer          | File(s)                                    | What it covers                              |
|----------------|--------------------------------------------|---------------------------------------------|
| Ledger rules   | `core/rust/tests/ledger_tests.rs`          | Transfer, balance, amount validation        |
| Loan rules     | `core/rust/tests/loan_tests.rs`            | Repayment, remaining principal, split       |
| Budget rules   | `core/rust/tests/budget_tests.rs`          | Over-limit detection, category filter       |
| Storage        | `core/rust/tests/storage_tests.rs`         | Schema creation, CRUD, sync records         |
| FFI bindings   | `core/rust/tests/binding_tests.rs`         | C ABI: validate, transfer, monthly payment  |
| Server API     | `server/tests/sync_api_tests.rs`           | push / pull / resolve / export / import     |
| E2E sync       | `tests/e2e/tests/sync_roundtrip_test.rs`   | Device A push → Device B pull              |
| E2E conflict   | `tests/e2e/tests/conflict_resolution_test.rs` | Conflict detection + resolution          |
| E2E backup     | `tests/e2e/tests/backup_restore_test.rs`   | Export → Import round-trip                  |
| iOS            | `apps/ios/Tests/AccountingAppTests.swift`  | AppState, budget model, loan, sync state    |
| Windows        | `apps/windows/AccountingApp.Tests/`        | MainViewModel, BudgetItem, sync lifecycle   |
