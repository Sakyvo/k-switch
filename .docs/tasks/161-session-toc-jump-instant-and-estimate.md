Status: done

## Parent

`.docs/tasks/160-session-toc-jump-perf-anchor.md`

## What to build

修复对话目录跳转卡顿：把 `scrollToMessage` 改为瞬时定位与顶部对齐；把 `estimateSize` 换成计入 `blocks` 体积的粗估函数（抽到会话工具函数里以便单测）；把落点高亮的 `setTimeout` 改为 ref + cleanup。新增最小 `@tanstack/react-virtual` 模块 mock 用于断言跳转参数。

## Acceptance criteria

- [x] 点击目录项时调用 `scrollToIndex(index, { align: "start", behavior: "auto" })`，不再出现 `behavior: "smooth"`。
- [x] 估算函数计入 `blocks`：含 `toolResult` 的消息估值明显大于同等 `content` 长度的纯文本消息，并有纯函数单测。
- [x] 切换会话或卸载时清除落点高亮定时器，不再出现卸载后 setState。
- [x] 目录项点击后落点高亮出现并在约 2 秒后消失。
- [x] 不新增运行时依赖；`overscan`/`gap`/目录列表结构未改。
- [x] 前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全部通过。

## Blocked by

None - can start immediately
