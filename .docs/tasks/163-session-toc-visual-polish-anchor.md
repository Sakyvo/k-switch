Status: anchor

## Problem

对话目录（`SessionToc`）有两个可见缺陷：

1. 弹窗版滚动容器只有 `overflow-y-auto`，没有 `.scrollbar-thin`；全局 `* { scrollbar-width: none }` 与 `::-webkit-scrollbar { display: none }` 把原生条隐藏，目录超过可视高度时既看不到条也无法拖动。
2. 目录项之间只有 `space-y-1` / `space-y-0.5` 的微小间距，相邻条目视觉上连成一片，难以区分。

## Decisions

- 滚动条只改弹窗（`SessionTocDialog`）；侧栏 `SessionTocSidebar` 的 Radix `ScrollArea` 保持 `type="hover"` 原样。
- 分割线两处都加：容器改 `divide-y` + `divide-border/60`，去掉 `space-y-*`，每项内边距统一 `py-2`。
- 保留 `rounded-lg`、hover 底色、序号徽章与 `line-clamp-2`。
- 规格见 `.docs/spec/session-readability.md`「目标与布局边界」与「列表与文件夹」。

## Constraints

- 不复用/改造 `src/components/ui/scroll-area.tsx` 共享组件。
- 不新增依赖；不改目录项数量、排序与点击行为。

## Out of scope

- 侧栏滚动条改常显。
- 右侧会话详情气泡之间的分割线。
- 目录项选中态或与滚动位置联动。

## Testing strategy

- 断言弹窗滚动容器带 `scrollbar-thin`。
- 断言目录列表容器使用 `divide-y` 且不含 `space-y-*`。
- 反向断言侧栏滚动区未被改成常显细条。
- 前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿。
