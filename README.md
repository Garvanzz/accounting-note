# 个人记账应用 (Accounting Note)

本地优先、跨端同步的个人记账工具，支持 iOS 和 Windows 原生客户端。

## 架构概览

```
apps/
  ios/        — SwiftUI 客户端 (iOS 17+)
  windows/    — WinUI 3 客户端 (Windows 10+)
core/rust/    — 共享 Rust 核心：领域规则 + SQLite 存储 + FFI 绑定
server/       — 轻量 Rust 同步服务 (actix-web)
shared/
  contracts/  — OpenAPI 规范 & JSON Schema
docs/         — 架构文档 & API 文档
tests/e2e/    — 端到端集成测试
```

## 技术栈

| 层         | 技术                              |
|-----------|-----------------------------------|
| iOS UI    | SwiftUI + XCTest                  |
| Windows UI| WinUI 3 + CommunityToolkit.Mvvm   |
| 共享核心   | Rust (cdylib + rlib)              |
| 本地存储   | SQLite via rusqlite               |
| 同步服务   | Rust actix-web REST API           |
| 契约规范   | OpenAPI 3.0 + JSON Schema         |

## 快速开始

### 运行 Rust 测试

```bash
cd core/rust && cargo test
cd server    && cargo test
cargo test --tests -p accounting-e2e
```

### 启动同步服务

```bash
cargo run -p accounting-server
# 默认监听 http://0.0.0.0:8080
```

### iOS

在 Xcode 中打开 `apps/ios/Package.swift` 并选择 iPhone 模拟器运行。

### Windows

在 Visual Studio 中打开 `apps/windows/AccountingApp.sln` 并运行 `AccountingApp`。

## 功能列表

- 账户管理（资产、负债账户）
- 收支流水（分类、搜索、统计）
- 借贷分期（摊销计算、还款记录）
- 预算控制（超支告警）
- 本地优先 SQLite 存储
- 自建同步（push / pull / conflict resolve）
- 全量备份导出 / 导入

## 测试文档

见 [testing.md](testing.md)

## 发布检查清单

见 [docs/release-checklist.md](docs/release-checklist.md)
