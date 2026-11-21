# 060-app-switcher-pi-order-and-visual-align.md

Status: review

## Parent

`.docs/tasks/000-ui-align-and-usage-removal-anchor.md`。

## What to build

应用切换器两处调整并跟随上游视觉：

1. **顺序**：pi 从末尾移到 Codex 后、Gemini 前；可见性设置（`AppVisibilitySettings`）中的开关列表顺序同步调整——两处同源顺序，避免一边变一边不变。
2. **视觉跟随**：切换器胶囊内边距、间隙、圆角、选中态权重对齐上游 3.20.3；本地优先原则下不引入上游的新功能元素（如状态心跳点等本次不评估的能力）。

## Acceptance criteria

- [x] 切换器从左到右顺序为 Claude → Claude Desktop → Codex → **pi** → Gemini → OpenCode → OpenClaw → Hermes；图标>8 个时行内不挤坏。
- [x] 设置页「主页面显示」列表顺序与切换器一致。
- [x] 切换器视觉与上游 3.20.3 一致（或明确标注 fork 刻意差异点在 UI 注释）；
- [x] 后端 `cargo fmt --check`、`v clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（断言顺序的单测新增/更新）。
- [x] 完成后刷新 `.target` 交付（与 060-065 合并验收列车一次构建），`delivery.json` 指纹更新，验收包追加 060 条目。

## Blocked by

None - can start immediately.
