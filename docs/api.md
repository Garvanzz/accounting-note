# API Reference

Base URL: `http://localhost:8080` (self-hosted)

All requests and responses use `Content-Type: application/json`.
Amounts are always integers in minor currency units (e.g. fen for CNY, cents for USD).

---

## Authentication

Simple bearer token shared between the server instance and its clients.
Configure via `SYNC_TOKEN` environment variable on the server.

```
Authorization: Bearer <token>
```

---

## Sync Endpoints

### POST /sync/push

Push local changes to the server.

**Request body:**
```json
{
  "deviceId": "uuid",
  "records": [
    {
      "entityType": "Transaction",
      "entityId": "uuid",
      "version": 1,
      "operation": "create",
      "deviceId": "uuid",
      "updatedAt": "2026-04-08T10:00:00Z",
      "payload": { ... }
    }
  ]
}
```

**Response 200:**
```json
{
  "appliedChanges": ["uuid1", "uuid2"],
  "conflicts": [
    {
      "entityId": "uuid",
      "serverVersion": 3,
      "clientVersion": 2,
      "serverRecord": { ... },
      "clientRecord": { ... }
    }
  ],
  "serverCheckpoint": "2026-04-08T10:00:01Z",
  "nextCursor": "cursor-opaque-string"
}
```

---

### GET /sync/pull

Pull server changes since a given cursor.

**Query parameters:**
| Param    | Type   | Description                                |
|----------|--------|--------------------------------------------|
| `since`  | string | Cursor returned by previous push/pull call |
| `limit`  | int    | Max records to return (default 200)        |

**Response 200:**
```json
{
  "records": [ { ... } ],
  "nextCursor": "cursor-opaque-string",
  "hasMore": false
}
```

---

### POST /sync/resolve

Client submits conflict resolution decisions.

**Request body:**
```json
{
  "deviceId": "uuid",
  "resolutions": [
    {
      "entityId": "uuid",
      "chosenVersion": "server",
      "mergedPayload": null
    }
  ]
}
```

**Response 200:**
```json
{ "resolvedCount": 1 }
```

---

## Backup Endpoints

### GET /backup/export

Export full data snapshot as JSON.

**Query parameters:**
| Param    | Type   | Description            |
|----------|--------|------------------------|
| `format` | string | `json` (default) / `csv` |

**Response 200:** Full account/transaction/loan/budget data.

---

### POST /backup/import

Restore from a backup snapshot. **This is destructive — existing data is replaced.**

**Request body:** Full snapshot object (same format as export).

**Response 200:**
```json
{ "importedEntities": 142, "restoredAt": "2026-04-08T12:00:00Z" }
```

---

## Error Responses

```json
{
  "error": "invalid_payload",
  "message": "Transaction amount must be non-zero",
  "field": "amount"
}
```

| HTTP Status | Meaning                  |
|-------------|--------------------------|
| 400         | Validation error         |
| 401         | Missing / invalid token  |
| 409         | Unresolved conflict      |
| 500         | Internal server error    |
