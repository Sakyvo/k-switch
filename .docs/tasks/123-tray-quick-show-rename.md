Status: done

## Parent

`.docs/tasks/012-kaiserreich-brand-and-polish-anchor.md`

## What to build

托盘设置项更名 + 死键清理：`settings.trayMenuOnLeftClick` 标题改为 zh「快速显示」/en「Quick Show」/ja「クイック表示」，三语描述保持不变。顺带删除三语 locale 中无任何代码引用的 `proxy.trayMenuOnLeftClick` 死键组。

## Acceptance criteria

- [x] 设置-通用中托盘项标题显示「快速显示」，描述不变，开关行为不变
- [x] `proxy.trayMenuOnLeftClick` 三语死键删除，i18n 一致性测试绿
- [x] 前端检查绿

## Blocked by

None - can start immediately
