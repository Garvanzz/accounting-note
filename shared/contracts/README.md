# Shared Contracts

JSON Schema definitions shared between clients and server.

## Files
- `domain.schema.json` — Entity shapes (Account, Transaction, Loan, Budget)
- `sync.schema.json` — Sync envelope used in push/pull payloads
- `sync.openapi.json` — OpenAPI 3 spec for the sync REST API (added in Task 4)
- `sync.responses.json` — Example API response payloads (added in Task 4)

## Versioning
Schema version is embedded in every sync record under the `version` field.
Clients must reject payloads with an unsupported schema version and prompt the user to upgrade.
