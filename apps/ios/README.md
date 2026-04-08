# iOS Client

SwiftUI-based iOS application for the personal accounting app.

## Requirements
- Xcode 15+
- iOS 17+ deployment target
- macOS for building

## Structure
```
App/
  AccountingApp.swift     - App entry point
  AppState.swift          - Global observable state
Features/
  Home/                   - Overview / dashboard
  Transactions/           - Transaction list and editor
  Loans/                  - Loan and installment management
  Budgets/                - Budget tracking
  Accounts/               - Account management
  Sync/                   - Sync status and controls
Storage/
  LocalStore.swift        - SQLite local persistence wrapper
Tests/
  AccountingAppTests.swift
```

## Build
```bash
xcodebuild build -project AccountingApp.xcodeproj -scheme AccountingApp
```
