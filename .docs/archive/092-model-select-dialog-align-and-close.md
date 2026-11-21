# 092-model-select-dialog-align-and-close.md

Status: done

## Parent

`007-mcp-row-ops-and-ui-polish-anchor.md`

## What to build

模型选择弹窗（ModelSelectDialog，claude/codex 单选与 pi 模型获取列表多选共用）两处修整：

1. 搜索输入框与下方模型行同宽对齐：统一水平留白，使输入框左右边缘与列表行的可点击区域边缘重合（当前输入框每侧窄 8px）；输入框内清除按钮的绝对定位随新留白一并调整。
2. 弹窗右上角加 X 关闭按钮（设计系统的 DialogContent 无内置 X 且遮罩点击被禁，当前只能靠 ESC / 取消 / 选中行关闭）。X 与「取消」走同一 onOpenChange 关闭通道，关闭时与现状一致地重置搜索与勾选状态；单选、多选两种模式都有。aria-label 使用 `common.close`，中英日三语可用。

## Acceptance criteria

- [x] 搜索框边缘与模型行可点击区域左右重合，视觉与悬停背景同宽
- [x] 清除查询的内嵌 X 在新留白下不挡输入文本
- [x] 两种模式右上角 X 均存在，点击关闭并重置内部状态
- [x] vitest：断言对齐类与关闭按钮渲染、点击关闭行为

## Blocked by

None - can start immediately
