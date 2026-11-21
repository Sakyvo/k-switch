# 109-window-size-1030x780.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

窗口默认宽/高改为 1030×780，minWidth/minHeight 调整为 940×640，防止极端缩进撞栈；最低断点阈值语义保持现行最小占位。

## Acceptance criteria

- [x] `tauri.conf.json` 窗口默认 1030×780、最小 940×640，生效于全新启动。
- [x] 无额外源码需要变更（布局已相对縮放），无自定测试。
- [x] 门户：pnpm + cargo 全绿；重建安装包流程通过。

## Blocked by

None — can start immediately
