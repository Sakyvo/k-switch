Status: done

## Parent

`.docs/tasks/012-kaiserreich-brand-and-polish-anchor.md`

## What to build

连码移除「磁盘配置更新提醒」功能：设置页开关（EditorToastSettings）、Claude/Codex/Gemini 三家配置编辑器里的条件 toast 分支、后端 `showDiskConfigToast` 设置字段（含 Rust 结构体字段与默认值链）、三语 i18n 键（diskRefreshTitle/diskRefreshDescription 及对应 defaultValue 字符串）、相关测试用例全部移除。磁盘变更后的静默自动刷新（live watch 的 refetch + 查询失效）保留不动。终态：磁盘被外部改动后无任何弹窗，界面直接按磁盘版本刷新。

## Acceptance criteria

- [x] `showDiskConfigToast` 在前后端全库无引用残留（grep 清零、tsc/clippy 绿）
- [x] 磁盘配置被外部修改后界面静默刷新，无 toast 弹出（既有 watch 测试保留并通过）
- [x] i18n 三语键与相关测试清理，全量 vitest/cargo test 绿

## Blocked by

None - can start immediately
