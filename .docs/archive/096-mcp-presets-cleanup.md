# 096-mcp-presets-cleanup.md

Status: done

## Parent

`007-mcp-row-ops-and-ui-polish-anchor.md`

## What to build

新增 MCP 表单的类型药丸调整：顺序为 自定义 → fetch → context7 → server-sequential-thinking；移除 time 与 memory 两个预设。预设 id `sequential-thinking` 更名为 `server-sequential-thinking`（与 npm 包 @modelcontextprotocol/server-sequential-thinking 一致），它同时是应用预设时生成条目的默认 id 与 MCP 面板徽章（docs/tags）的匹配键。中英日三语移除 time/memory 预设文案并把 sequential-thinking 描述键随迁。

## Acceptance criteria

- [x] 药丸顺序与集合为 自定义 / fetch / context7 / server-sequential-thinking
- [x] 应用该预设生成的 MCP 条目 id 为 server-sequential-thinking
- [x] 面板上该 id 的磁盘行仍命中预设徽章（docs/tags）
- [x] zh/en/ja 三份 locale 无 time、memory 预设残留键（手册与占位示例同步更新）
- [x] vitest：`pnpm typecheck && pnpm format:check && pnpm test:unit` 全绿

## Blocked by

None - can start immediately
