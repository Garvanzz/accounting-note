# Architecture

## Overview

```
┌──────────────────────────────────────────────────────────┐
│                       Clients                             │
│  ┌─────────────────────┐   ┌─────────────────────────┐   │
│  │  iOS (SwiftUI)      │   │  Windows (WinUI 3)       │   │
│  │  apps/ios/          │   │  apps/windows/           │   │
│  └────────┬────────────┘   └────────────┬────────────┘   │
│           │  FFI / Swift-Rust-Interop   │  FFI / P/Invoke │
│  ┌────────▼────────────────────────────▼────────────┐    │
│  │         Shared Rust Core  (core/rust/)            │    │
│  │  domain rules · ledger · loans · budgets          │    │
│  │  SQLite storage · sync records                    │    │
│  └──────────────────────┬────────────────────────────┘    │
└─────────────────────────┼──────────────────────────────── ┘
                          │ REST / JSON (incremental sync)
              ┌───────────▼────────────────┐
              │  Sync Server  (server/)     │
              │  POST /sync/push            │
              │  GET  /sync/pull            │
              │  POST /sync/resolve         │
              │  GET  /backup/export        │
              │  POST /backup/import        │
              └────────────────────────────┘
```

## Layers

### Native UI (clients)
Each platform renders with its native toolkit.
Platform-specific concerns (push notifications, file sharing, widgets) live here only.

### Shared Rust Core
All accounting business rules live here to ensure identical behaviour on every platform.
Exposed to Swift via C FFI headers and to C# via P/Invoke.

Key modules:
| Module       | Responsibility                                           |
|--------------|----------------------------------------------------------|
| `domain`     | Entity types, validation, value objects                  |
| `ledger`     | Apply transactions, compute balances, transfer logic     |
| `loan`       | Amortisation schedule, repayment reduction               |
| `budget`     | Category spend aggregation, over-limit detection         |
| `storage`    | SQLite schema, repositories (CRUD + queries)             |

### Sync Protocol
Clients write to local SQLite first (offline-first), then push/pull diffs via REST.
Server stores a canonical log; clients reconcile conflicts locally.

Sync flow:
```
client                          server
  │  POST /sync/push {records}    │
  │ ──────────────────────────►   │
  │  { applied, conflicts, cursor}│
  │ ◄──────────────────────────── │
  │  GET /sync/pull?since=cursor  │
  │ ──────────────────────────►   │
  │  { records, nextCursor }      │
  │ ◄──────────────────────────── │
```

### Local Storage
SQLite database per device. Schema managed by Rust core.
Tables: `accounts`, `transactions`, `loans`, `loan_payments`, `budgets`, `sync_records`.

## Key Decisions

| Decision | Rationale |
|----------|-----------|
| Rust shared core | Single source of truth for domain rules; testable without UI |
| SQLite (bundled) | Zero-config, file-based, works offline, cross-platform |
| Minor-unit integers | Avoid floating-point rounding for currency |
| Basis points for interest | Precise integer representation of rates |
| Incremental sync with cursor | Low bandwidth; works over poor connectivity |
| Last-write-wins + conflict report | Simple for personal use; user can manually resolve |
