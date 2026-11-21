# 110-form-card-strip-and-two-column.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

拔除供应商表单（Claude/Codex/Hermes 等）顶层的“卡纸磨砂”容器（`glass rounded-xl p-6 border border-white/10`），对齐 pi 表单纯净纸面；同时在视宽 ≥1280 时让表单及设置页的关键区块进入双列展示（除供应商列表卡片流与提示词/关于页单列豁免）。

## Acceptance criteria

- [x] ProviderForm 顶部容器不再携带 glass/rounded-xl/border/white-10；表单在 xl 断点（≥1280px）呈现 ≥2 列布局（字段区 grid-cols 提升）。
- [x] 设置页高级页各 section 在 xl 断点双列分布（沿用 Accordion 宽度分配）。
- [x] 供应商列表 / 提示词管理 / 关于页保持单列（坏蛋路径断言或 reviewer 见证）。
- [x] 供应商列表卡片流单列不变；供应商表单各组字段间垂直距无变化。
- [x] 门户：pnpm vitest 及 tsc/prettier 全绿；前端测试断言类存在与玻璃卡移除。
