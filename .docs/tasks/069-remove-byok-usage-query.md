# 069-remove-byok-usage-query.md

Status: done

## Parent

`001-pi-ui-converge-and-usage-removal-anchor.md`

## What to build

全局移除 BYOK 用量查询（决策见 `.docs/adr/0010-remove-byok-usage-query.md`）。前端：删除供应商表单中的用量查询配置入口（默认模板选择、脚本编辑器、`?`、`检查配置` 与各模板校验入口）及「配置用量查询」入口动作、用量查询相关 hooks 与展示组件。后端：删除 `usage_script` 服务（默认模板、用户脚本、额度校验、自动查询调度）、`testUsageScript` 命令，以及托盘快速切换菜单中的配额显示项。保留两项兼容：deeplink 的 `usageScript` 参数仍被解析接受但忽略执行（不让旧深链报错）；存量 Provider `meta.usage_script` 字段不迁移、不删除、不读取执行。注意与 064/065 的 token 用量统计移除（ADR 0009）是不同功能，勿动统计域残留。

## Acceptance criteria

- [ ] 供应商表单与卡片操作中不再出现任何用量查询相关入口；`tsc --noEmit` 与 grep 出口清单证明无残留引用
- [ ] Rust 侧 `usage_script.rs`、自动查询调度、`testUsageScript` 命令与托盘配额项删除；相关 i18n 键三语同步清理
- [ ] deeplink 携带 `usageScript` 参数时不报错、静默忽略，有测试覆盖
- [ ] `meta.usage_script` 存量字段原样保留在数据中（不迁移不删除），有迁移/兼容测试
- [ ] `cargo fmt --check && cargo clippy -- -D warnings && cargo test` 与前端 gate 全绿（见锚卡）

## Blocked by

None - can start immediately
