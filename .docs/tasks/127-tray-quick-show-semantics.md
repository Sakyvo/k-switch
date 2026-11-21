Status: done

## Parent

`.docs/tasks/013-provider-form-and-brand-polish-anchor.md`

## What to build

修正“快速显示”开关语义：开启时左键托盘图标直接打开并聚焦主窗口，关闭时左键显示菜单；右键始终显示菜单。同步设置默认值、文案、Rust 托盘处理、平台分支与既有设置兼容行为。

## Acceptance criteria

- [x] Windows/macOS 上开关开启时左键释放打开主窗口，关闭时显示菜单。
- [x] 右键行为不变，Linux 平台约束保持明确且有测试覆盖。
- [x] 默认设置、迁移/反序列化和三语文案与新语义一致。
- [x] Rust 单测与 WindowSettings 前端测试覆盖反转后的行为。

## Blocked by

None - can start immediately
