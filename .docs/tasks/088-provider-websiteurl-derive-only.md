Status: open

## Parent

`.docs/tasks/005-october-maintenance-anchor.md`

## 说明

076 的「存量手填 `websiteUrl` 优先」规则撞上官网域名迁移（73m9：0w0.hk → connet-z.com），表单已没手填入口，历史值成不可见化石。

## What to build

- **弃用存量 `websiteUrl`**：前端展示/点击一律由 baseUrl 派生（非 Claude 删末尾 `/v1`，Claude 不变）；后端保存/迁移径把存量 `websiteUrl` 字段**移除掉**（不写回）。
- **渲染面**：`src/lib/websiteUrl.ts`、`src/components/providers/ProviderCard.tsx` 上的"存量手填优先"分岔删除；不再需要其他 fallback。
- **存储面**：迁移或者写入路径上，DeepMerge 时剔除 `websiteUrl`；不写合报错；导入路径导入时如果带 `websiteUrl`，扫时剔除（deep link / SQL import 过滤）。
- **兼容**：任何提及 `websiteUrl` 的 codepath 都换成「一律 baseUrl 派生」语义不变。

## Acceptance criteria

- [ ] 73m9 重新加载后卡片显示 `https://connet-z.com`，不再是 `https://0w0.hk/`。
- [ ] Claude 供应商（Anthropic）模式不变。
- [ ] 存量 `websiteUrl` 在保存后真的从 DB 里消失（migration 有“清字段”测试）。
- [ ] 前端 typecheck/format/vitest 全绿；后端测试补“websiteUrl 被清除”断言。

## Blocked by

- 无
