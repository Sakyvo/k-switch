Status: done

## Goal

让 Claude/Codex 表单的 base url 与 API Key 两列底部齐平，并把地址提示条改为横跨整行的黑底白字提示。

## Context

`EndpointField` 在输入框下方渲染提示块（当前 `bg-primary text-primary-foreground`），只在 base url 列内，导致该列比 API Key 列高出一个提示块；暗色主题下 `bg-primary` 还会反成白底。

## Requirements

- 提示条从 base url 列内移出，作为双列下方横跨整行的提示条。
- 提示条固定黑底白字（`bg-gray-950 text-white`），暗色主题保持黑底。
- 两列盒底天然齐平，提示不被挤成窄条。
- 保留「完整 URL」切换时的 alternate hint 语义。

## Acceptance

- Claude 与 Codex 编辑面板 base url / API Key 两列底部对齐。
- 提示条在浅色与暗色主题下均为黑底白字，跨整行显示。
