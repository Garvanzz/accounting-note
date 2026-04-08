# Release Checklist — v0.1.0

## Functional requirements

- [ ] 本地数据库可用（SQLite 建表无报错）
- [ ] 账户可增删改（`repository::insert_account` / `get_account` / `list_accounts`）
- [ ] 流水可增删改查（`insert_transaction` / `get_transaction` / `list_transactions_for_account`）
- [ ] 借贷可还款（`remaining_principal` 正确递减）
- [ ] 预算可超支提示（`is_over_limit` 返回 true，UI 显示警告）
- [ ] 同步可往返（push → pull 返回正确 cursor）
- [ ] 冲突可保留（resolve 端点接受 resolutions，返回 resolvedCount）
- [ ] 备份可导出（export 返回 `exportedAt` + `data` 结构）
- [ ] 备份可恢复（import 返回 `importedEntities` 数量正确）

## Test gates

- [ ] `cargo test -p accounting-core` — 全部通过
- [ ] `cargo test -p accounting-server` — 全部通过
- [ ] `cargo test -p accounting-e2e` — 全部通过
- [ ] iOS XCTest — 全部通过
- [ ] Windows xUnit — 全部通过

## Build targets

- [ ] Rust core 编译为 `cdylib` (`cargo build --release`)
- [ ] 服务端可启动 (`cargo run -p accounting-server`)
- [ ] iOS Debug build 无编译错误
- [ ] Windows Debug build 无编译错误

## Security & quality

- [ ] 无硬编码密钥或凭据
- [ ] SQLite WAL 模式已启用
- [ ] Foreign keys 已启用 (`PRAGMA foreign_keys=ON`)
- [ ] FFI 字符串不泄漏（`core_free_string` 正确释放）

## Documentation

- [ ] `docs/architecture.md` — 架构概述
- [ ] `docs/api.md` — REST API 文档
- [ ] `shared/contracts/sync.openapi.json` — OpenAPI 规范
- [ ] `CHANGELOG.md` — 版本历史
- [ ] `testing.md` — 测试指南
