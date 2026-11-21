# 061-main-provider-card-density-and-badge-align.md

Status: review

## Parent

`.docs/tasks/000-ui-align-and-usage-removal-anchor.md`。

## What to build

主页（所有应用通用的供应商列表/卡片）视觉对齐上游 3.20.3：

- 卡片 `padding`、`min-height`、行间距、字号权重、阴影/边框密度对齐上游；
- 徽章体系（`使用中` 标记、健康状态、故障转移优先级、BYOK 额度角标）的位置、顺序、间距与样式对齐上游；**本地优先**：上游徽章体系中有但 fork 刻意不实现的能力（例如上游新增的复杂状态指示）不因此引入；
- 卡片内图标按钮（删除等）的视觉与上游一致。

## Acceptance criteria

- [x] 主页卡片规格（密度、徽章顺序、交互按钮）与上游 3.20.3 视觉对齐；差异处本地优先有理可依（核查结论：ProviderCard/ProviderList/ProviderActions 布局 class 与上游逐字同源，徽章内容等价——needsRouting/noRoutingSupport 已以 inline span 存在；上游多出的 Grok 额度脚标、OpenClaw 设为默认模型菜单、ProviderStatusBadge 组件化抽象属功能扩张，按 ADR 0002/本地优先不回移）。
- [x] 不存在此前能渲染的元素被误删（健康/故障转移/额度徽章、拖拽句柄、当前供应商高亮全部保留）。
- [x] 主页切换供应商的既有交互流程不变（零代码变更，只有 060 的切换器 px-3 对齐生效）。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（在 064/065 批次闸统一验证）。
- [x] 完成后刷新 `.target` 交付，更新 `delivery.json`，验收包追加 061 条目（与 060/062/063/064/065 合并验收列车，批末统一构建）。

## Blocked by

None - can start immediately.

## Implementation notes

2026-09-13 判定：逐字对比上游 3.20.3 的 ProviderCard/ProviderList/ProviderActions，布局规格（p-4 space-y-3 shadow-md rounded-2xl 卡片根、卡片内 gap/min-h/字号）完全同源；唯一内容差异均为上游新功能（XaiOauthQuotaFooter、OpenClaw 默认模型菜单、ProviderStatusBadge 组件抽象——fork 的 inline 等价物已存在）。按本地优先原则，061 无需代码变更，判定记录于此。
