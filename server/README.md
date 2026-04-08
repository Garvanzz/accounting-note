# Sync Server

Lightweight Rust REST API for incremental sync and backup.

## Responsibilities
- Accept push payloads from clients (new/updated records since last sync)
- Return missed changes to clients (pull since checkpoint)
- Detect and report conflicts without data loss
- Provide full backup export and restore endpoints

## Endpoints
| Method | Path            | Description                     |
|--------|-----------------|---------------------------------|
| POST   | /sync/push      | Client pushes local changes     |
| GET    | /sync/pull      | Client pulls server changes     |
| POST   | /sync/resolve   | Client resolves conflicts       |
| GET    | /backup/export  | Full backup snapshot (JSON/CSV) |
| POST   | /backup/import  | Restore from backup             |

## Build & Test
```bash
cd server
cargo build
cargo test
```

## Running
```bash
cargo run -- --port 8080
```
