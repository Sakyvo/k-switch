Status: anchor

## Problem

对话目录点击跳转卡顿：`scrollToMessage` 对动态测量虚拟列表使用 `behavior: "smooth"`。`@tanstack/virtual-core@3.13.23` 的 `scrollToIndex` 先按估值发起原生平滑滚动，随后 `scheduleScrollReconcile()` 逐帧以 `behavior: "auto"` 修正目标偏移（上限 5 秒），静态估值 `estimateSize: () => 120` 又严重低估含工具输出的消息，两者互相对抗，导致持续卡顿。

另有一处独立缺陷：Claude 供应商表单「1M」表头与下方勾选框列错位。

## Decisions

- 目录跳转改瞬时定位 + 顶部对齐（`behavior: "auto"`、`align: "start"`），以落点高亮作为反馈。
- `estimateSize` 按内容粗估并计入 `blocks` 体积；含 `toolResult` 的块给更大基线。
- 落点高亮定时器改为 ref + cleanup，切换会话或卸载时清理。
- 不做：窄屏侧栏条件挂载、`renderMarkdown` 缓存（根因修复后再评估）。
- 表头网格去掉 `px-1` 并把「1M」单元格居中；「模型角色」表头不动。
- 新增最小 `@tanstack/react-virtual` 模块 mock 以断言跳转参数。

## Constraints

- 长期约束见 `.docs/adr` 之外的 `.docs/spec/session-readability.md`「对话目录跳转」一节。
- 不新增运行时依赖；不改虚拟列表的 `overscan`/`gap`；不改目录列表结构与数量。

## Out of scope

- 会话详情虚拟列表的其它性能改造。
- 目录列表虚拟化或数量上限。
- 其它表单的网格对齐。

## Testing strategy

- 估算函数抽为纯函数并单测。
- 组件测试（配合 `react-virtual` mock）断言点击目录项时 `scrollToIndex` 收到 `{ align: "start", behavior: "auto" }`。
- 现有页面测试补充「点击目录项不报错、落点高亮出现」。
- 前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿。
