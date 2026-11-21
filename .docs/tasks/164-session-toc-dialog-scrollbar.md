Status: done

## Parent

`.docs/tasks/163-session-toc-visual-polish-anchor.md`

## What to build

给对话目录弹窗的滚动容器追加 `.scrollbar-thin`，使目录超过可视高度时出现常显细滚动条并可拖动。侧栏 `SessionTocSidebar` 的 Radix `ScrollArea` 保持原样不动。

## Acceptance criteria

- [x] `SessionTocDialog` 的滚动容器同时具备 `overflow-y-auto` 与 `scrollbar-thin`。
- [x] 复用 `index.css` 既有的 `.scrollbar-thin`，不新增内联滚动条样式。
- [x] 侧栏滚动区未被改动（不含 `scrollbar-thin`、未改 `ScrollArea` 的 `type`）。
- [x] 共享组件 `src/components/ui/scroll-area.tsx` 未被修改。
- [x] 有测试断言弹窗滚动容器带该类，且侧栏不带。
- [x] 前端 `tsc --noEmit`、`prettier --check`、`vitest run` 通过。

## Blocked by

None - can start immediately
