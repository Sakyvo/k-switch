Status: done

## Goal

将兼容格式服务端点提示放在 Base URL 输入框正下方。

## Requirements

- 顺序为 Base URL 标题/输入框/提示条。
- 提示条位于 Base URL 左列，宽度与输入框一致，不插入 API Key 与右列区域之间。
- Claude/Codex 统一布局，保留不同 API 格式和完整 URL 的提示语义。
- 黑底白字，暗色主题不反转。

## Acceptance

- 组件结构测试确认提示条是 Base URL 字段的后继节点；截图验收两端一致。
