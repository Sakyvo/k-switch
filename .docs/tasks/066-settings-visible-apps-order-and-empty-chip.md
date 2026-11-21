# 066-settings-visible-apps-order-and-empty-chip.md

Status: done

## Parent

`001-pi-ui-converge-and-usage-removal-anchor.md`

## What to build

设置页「主页面显示」的顺序定稿与空 chip 修复。可见性设置列表按序渲染：Claude Code → Codex → pi → OpenCode → Hermes → OpenClaw → Gemini → Claude Desktop；删除 APP_CONFIG 中重复注册的 pi 项（空 chip 的直接根因），并保证 AppSwitcher 的 `ALL_APPS` 顺序、App 启动时的默认激活应用 fallback 与该定稿顺序一致。此项不动各应用的默认可见性取值，只定序与去重。060 已调过切换器顺序，本卡补齐设置页与 fallback 两处并对齐所有消费方。

## Acceptance criteria

- [ ] 设置页「主页面显示」列表严格按上述顺序渲染，pi 只出现一次且无空白 chip
- [ ] AppSwitcher 展示顺序与设置页一致
- [ ] 当前应用被隐藏/不可用时回退到的默认应用为该顺序中第一个可见项
- [ ] 各应用默认可见性取值不变
- [ ] 新增/更新的 vitest 用例覆盖顺序断言、去重断言与 fallback；`pnpm typecheck && pnpm format:check && pnpm test:unit` 全绿

## Blocked by

None - can start immediately
