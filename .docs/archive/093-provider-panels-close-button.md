# 093-provider-panels-close-button.md

Status: done

## Parent

`007-mcp-row-ops-and-ui-polish-anchor.md`

## What to build

FullScreenPanel 增加可选的右上角 X 关闭按钮参数，仅在以下三处开启：供应商添加（AddProviderDialog）、供应商编辑（EditProviderDialog）、pi 供应商表单（PiProviderFormPanel）。X 与左上角返回箭头调用同一个 onClose——供应商编辑的脏状态「放弃修改」确认因此照常生效。未开启参数的其余面板（MCP 表单、端点测速、通用配置档案、Skills 仓库等）保持不变。aria-label 三语。

## Acceptance criteria

- [x] 三处目标面板右上角出现 X，点击与返回箭头同语义
- [x] 供应商编辑存在未保存修改时点 X，先弹放弃确认而非直接关闭
- [x] 未开启的面板渲染中不出现 X（回归断言）
- [x] vitest 覆盖参数开/关两态与同通道关闭

## Blocked by

None - can start immediately
