Status: done

## Parent

`.docs/tasks/163-session-toc-visual-polish-anchor.md`

## What to build

在对话目录的弹窗与侧栏两处列表项之间加淡灰分割线：容器改用 `divide-y` + `border-border/60`，去掉 `space-y-1` / `space-y-0.5`，每项内边距统一为 `py-2`，保留 `rounded-lg` / hover 底色 / 序号徽章 / `line-clamp-2`。两处渲染保持一致。

## Acceptance criteria

- [x] 弹窗与侧栏的目录列表容器均使用 `divide-y`，且不再含 `space-y-*`。
- [x] 分割线颜色为 `divide-border/60`（淡灰、随主题切换）。
- [x] 每项内边距为 `py-2`；圆角、hover 底色、序号徽章与两行截断保持不变。
- [x] 目录项数量、排序与点击行为未变。
- [x] 有测试断言两处容器均使用 `divide-y` 且不含 `space-y-*`。
- [x] 前端 `tsc --noEmit`、`prettier --check`、`vitest run` 通过。

## Blocked by

None - can start immediately
