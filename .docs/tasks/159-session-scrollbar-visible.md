Status: done

## Parent

`.docs/tasks/156-session-ui-polish-anchor.md`

## What to build

在 `src/index.css` 提取常显细滚动条工具类 `.scrollbar-thin`（宽度、圆角、thumb 颜色、hover 加深，兼容 `scrollbar-width` 与 `::-webkit-scrollbar`），应用到右栏消息滚动容器，并把 `DeepLinkImportDialog` 的内联滚动条样式改为复用该类。左栏 Radix `ScrollArea` 保持不动。

## Acceptance criteria

- [x] 右栏消息区应用了 `.scrollbar-thin`（CSS 规则层级与类应用有测试；视觉与拖动手感待人工验收）。
- [x] `.scrollbar-thin` 定义在 `index.css`（位于 `@layer` 之外，避免被全局 `display:none` 按层级压制），不再有内联滚动条样式副本。
- [x] `DeepLinkImportDialog` 复用同一个类，显示效果不变。
- [x] 左栏 `ScrollArea` 与虚拟滚动行为未改变。
- [x] 前端 typecheck、format check 与相关测试通过（`SessionScrollbar.test.tsx` 3 项）。

## Blocked by

None - can start immediately
