# 065-drop-usage-stats-backend-and-tables.md

Status: review

## Parent

`.docs/tasks/000-ui-align-and-usage-removal-anchor.md`。

## What to build

token 使用统计的完整后端拆除（v14 迁移）。范围：

- 删除 `src-tauri/src/commands/usage.rs`、`src-tauri/src/services/usage_stats.rs`、`src-tauri/src/services/session_usage.rs`、`src-tauri/src/services/session_usage_codex.rs`、`src-tauri/src/services/session_usage_gemini.rs` 以及相对间接的 `proxy::stats::*` 或 `response_processor.rs` 中用量提取段；
- 删除 tauri 命令注册表对这些命令的引用；
- 新 **schema 迁移 v14**：`DROP TABLE proxy_request_logs`、`DROP TABLE model_pricing`、`DROP TABLE usage_daily_rollups`、`DROP TABLE session_log_sync`；迁移成功后 `PRAGMA user_version = 14`；升级前仍自动备份（`backup.rs` 的行为保持不变）；
- `backup.rs` / `official_migration.rs` 中被删表的所有 SQL 引用同步清理；
- 会话浏览（`session_manager.rs` 或对应逻辑）若曾写 `session_log_sync`，改为纯磁盘直读（ADR 0005 本来就是如此，若现状被中途借用统计表则回退）；
- 历史语义不变量仍成立：「合法历史」==「数据库内所有表存在但没有非默认行」依旧保留原有定义，只去掉这 4 张表的判断。

## Acceptance criteria

- [x] `~/.k-switch/k-switch.db` 升级后不再含这四张表；
- [x] 从空库启动首次迁移后无错误、能正常进入 app；
- [x] 老的 K Switch 数据库首次启动 v1.x 版本时自动备份原 `.db` 并成功走到 v14；
- [x] `official_migration` 套件不回归（导入路径不受影响）；
- [x] 会话浏览功能：会话列表等仍可展示（若曾依赖统计表则此处应改为直读，验证）。
- [x] `model_pricing` 无相关接口残留（前端已删）；
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿；新建实例 seed 行为不变（seed 数据不依赖统计表）。
- [x] 重建 NSIS 并刷新 `.target` 交付（与 060-065 合并验收列车一次构建），`delivery.json` 指纹更新，验收包追加 065 条目。

## Blocked by

- `064-remove-usage-stats-ui.md`（先拆 UI 引用，再删后端，降低失联风险）
