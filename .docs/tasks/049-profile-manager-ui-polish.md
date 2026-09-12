# 049-profile-manager-ui-polish.md

Status: review

## Parent

`.docs/tasks/048-common-config-profile-kind-split.md` 的后续修正（048 人工验收中发现）。

## What to build

048 分功能验收后的五个 UI 修正点：

1. **分割线去重**：编辑供应商页「通用配置档案」与「供应商配置档案」两个区块之间当前出现两条相邻分隔线（两实例容器均为 `border-y` 叠放所致）。供应商区块容器改为只保留下边线，两区块之间只呈现一条线；其余边线不动。

2. **管理档案弹窗类别同步**：当前弹窗按入口 `kind` 只加载一类档案，且「全局/供应商」开关只控制新建种子类型，不切换正在查看的档案——从全局入口进就永远看全局，从供应商入口进则服务商侧正常但全局侧是假的。改为：弹窗始终加载全部档案；开关成为「当前查看类别」状态（默认取进入入口的类别）；切换类别时若有未保存草稿，走既有放弃确认框，确认后选中目标类别的 default（无 default 则第一条），编辑器内容跟随刷新。

3. **移除「复制 default 为新档案」全链路**：删除弹窗按钮、Tauri 命令 `copy_default_common_config_profile` 及其注册、前端 `copyDefaultCommonConfigProfile` API、后端模板层 `copy_default_to_new_profile(_with_kind)` 函数与全部相关测试（前端 `CommonConfigProfileTemplates.test.tsx`、后端 `common_config_templates.rs` 中 copy 用例、msw handler）。

4. **「服务商」→「供应商」全局更名**：zh.json 全部用户可见文案中的「服务商」改为「供应商」（约 22 处，含「服务商路由配置」「服务商配置档案」「新建服务商通用配置」等）；`CONTEXT.md` 术语「服务商路由配置」「服务商通用配置」改名为「供应商路由配置」「供应商通用配置」并同步 avoid 列表。en/ja 不动（本来就是 provider）；历史 issue/ADR 文档不改写。

5. **「磁盘配置已被外部修改」toast 默认隐藏**：`AppSettings` 新增 `show_disk_config_toast: bool`（`#[serde(default)]`，设备级，默认 false=不弹）；设置页「常规」新增开关「磁盘配置被外部修改时提示」（三语文案）；Codex/Gemini/Claude 三个分层编辑器的 `useLiveConfigWatch` 回调读取该设置，默认只刷新数据不弹 toast。

## Acceptance criteria

- [ ] 编辑供应商页两档案区块之间仅一条分隔线，其余边线观感与现状一致。
- [ ] 管理档案弹窗：从全局「管理档案」进入默认显示全局类别；从供应商「管理档案」进入默认显示供应商类别；切换类别时档案列表与编辑器内容同步切换；有脏草稿时切换弹既有放弃确认框。
- [ ] 「复制 default 为新档案」在 UI、命令注册、前后端 API、测试与 msw handler 中无残留（grep 全空）。
- [ ] zh 界面不再出现「服务商」（grep zh.json 为空）；`CONTEXT.md` 术语已更名且 avoid 同步；en/ja 无改动。
- [ ] 默认不再弹「磁盘配置已被外部修改，已按磁盘版本刷新」；设置→常规打开开关后恢复弹出；设置持久化。
- [ ] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks`（lib + 受影响集成套件）全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿。
- [ ] 完成后重建 NSIS 并刷新 `.target` 交付，`delivery.json` 指纹更新，验收包追加 049 条目。

## Implementation notes（049 验收反馈热修，2026-09-05）

- 弹窗类别切换不生效的真因在**后端**：`list_profiles_with_live_default_by_kind(kind=None)` 只算一次全局实时视图，却把所有 default 的内容都替换成全局文本，导致供应商 default 显示全局内容、视觉上「切换不过去」。修复：按每个 default 自身 kind 取对应实时视图。回归测试 `listing_all_kinds_keeps_each_default_live_view_separate`。
- 区块空隙过大：表单 `space-y-6` 与两档案区块各自 `py-4` 叠加。修复：ProviderForm 中两档案实例包 `space-y-0`，供应商实例 `pt-2 pb-4 border-b`（紧邻且只保底部边线收口）。

## Blocked by

None - can start immediately
