# 068-pi-toolbar-visibility.md

Status: done

## Parent

`001-pi-ui-converge-and-usage-removal-anchor.md`

## What to build

pi 模式下不再隐藏工具栏按钮：Skills / Sessions / MCP / Prompts / `+` 全部照常显示。`+` 在 pi 模式下打开 pi 自有 PiProviderFormPanel——把「打开新增表单」状态从 PiPage 提升到工具栏可达的层级（openAdd 提升）；同时删除 pi 页底部的「添加供应商」按钮。Skills 与 MCP 复用既有全局面板，对 pi 作为初始选中项做兼容处理；Sessions 与 Prompts 在 pi 模式下显示「pi 暂不支持」占位视图，不接任何后端读取。不做上游 3.20.3 的 pi 会话扫描与 pi 提示词真实支持（PRD Out of Scope 不变）。

## Acceptance criteria

- [ ] pi 模式下工具栏五个入口全部渲染且可点
- [ ] `+` 打开 PiProviderFormPanel 新增表单（全屏子页），保存后回到 pi 列表；pi 页底部不再渲染「添加供应商」按钮
- [ ] Skills / MCP 面板在 pi 模式下打开为全局面板语义，pi 为初始选中（若面板有选中项概念）
- [ ] Sessions / Prompts 在 pi 模式下渲染「pi 暂不支持」占位，不发起会话/提示词相关后端调用
- [ ] 其余应用模式下工具栏行为零变化
- [ ] vitest 覆盖上述断言；构建级 gate 全绿（见锚卡）

## Blocked by

None - can start immediately
