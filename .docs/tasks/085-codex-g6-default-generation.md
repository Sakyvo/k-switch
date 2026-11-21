Status: open

## Parent

`.docs/tasks/005-october-maintenance-anchor.md`

## 说明

gpt-6 / 6.1 系列已发布（models.dev 2026-10-02：gpt-6-astra 9-04、gpt-6-sol/luna 9-22、gpt-6.1-sol 9-29）。K Switch 里仍处于 5.6 的预填、候选和固定值。

## What to build

- **全局默认模型**默认从 `gpt-5.6-sol` 换 `gpt-6-astra`：修改者包括 `src-tauri/src/provider.rs`（`unwrap_or_else`、`codexDefaultTemplate`）、`src/components/providers/forms/ProviderForm.tsx`（query 默认值）、`src/components/providers/forms/CodexFormFields.tsx`（`globalDefaultModel` prop 默认值、`globalModelCandidates`）、`src/components/providers/forms/codexConfigUtils.ts` 相关常量、i18n 三语 placeholder、msw 及集成测试默认。 CONTEXT.md「Codex 全局默认模型」词条已在 grill 落点同步。
- **候选下拉可手动输入**：Codex 全局默认模型控件从「下拉」改为「可输入 + 下拉候选」（可自由输 `gpt-6-astra-custom` 之类的 relay 别名），候选列表 `[gpt-6-astra, gpt-6.1-sol, gpt-6-sol, gpt-6-luna, gpt-5.6-sol]`。
- **菜单映射显示名候选**同补 6 / 6.1 族名（`Codex 菜单映射`受控 dropdown 的 preset 集，调用处往下逢）。
- **数据库定价表** `src-tauri/src/database/schema.rs` 补 gpt-6 / 6.1 系列行：**价格数值只从 models.dev 抓下来的 cost 字段汇报**（`C:\tmp\modelsdev-20261002.json`），不臆造。
- **模型测试目标** codex 默认 `gpt-5.6-sol@low` → `gpt-6-astra@low`（涉及后端默认 settings 常量、stream-check 阈值、msw state、集成测试）。
- **pi 画像目录** `src-tauri/pi-model-profiles.md` 补充行：`gpt-6`（ctx=278528, thinking=`-`, 汇总 6 族同值一行即可，注意与现有 `gpt-6.1` 位置的覆盖顺序）、`gpt-6.1`（同值）。grok-4.5/4.6/4.7 行正式入目录（现已有）。

## Acceptance criteria

- [ ] 供应商表单里 Codex 全局默认模型可以是 `gpt-6-astra`，也可以手输任意别名；候选含 5 项。
- [ ] 菜单映射显示名下拉能看到 gpt-6.1-sol / gpt-6-sol 等候选。
- [ ] `ls src-tauri/pi-model-profiles.md` 增 gpt-6 / gpt-6.1 行、且 278528（272×1024）正确。
- [ ] 定价表含 gpt-6 系列记录，数值与 models.dev cost 对齐。
- [ ] 前后端 fmt/typecheck/clippy/测试全绿；旧默认值 `gpt-5.6-sol` 只出现在 legacy/迁移测试场景。

## Blocked by

- 无
