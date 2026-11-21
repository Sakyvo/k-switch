Status: done

## Goal

在控件层收口黑白红品牌：主按钮与激活态由蓝改 `primary`，开关选中态由绿改 `primary`，同时保留语义色边界。

## Context

蓝色分别来自 `src/components/ui/button.tsx` 的 `default` variant（`bg-blue-500`）与 `src/components/ui/tabs.tsx` 的 `data-[state=active]:bg-blue-500`；开关绿来自 `src/components/ui/switch.tsx` 的 `data-[state=checked]:bg-emerald-500`。三处为设计令牌集中点。

## Requirements

- `button.tsx` 主按钮改 `bg-primary text-primary-foreground`（亮色黑底白字、暗色白底黑字）。
- `tabs.tsx` 激活态改 `bg-primary`。
- `switch.tsx` 选中态改 `bg-primary`。
- 保留：健康/在线/代理接管状态绿、`destructive` 危险红、URL 与模型链接蓝。
- `mcp` 按钮变体（emerald）是否保留需按「控件状态」边界判断。

## Acceptance

- 设置页语言/主题/主页面显示选中态、供应商「启用」按钮、保存按钮、开关选中态均为黑白；无蓝色主按钮残留。
- 语义色（健康、danger、链接）未被误改，相关测试通过。
