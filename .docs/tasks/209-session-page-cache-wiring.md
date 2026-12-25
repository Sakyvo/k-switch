Status: done

## Parent

`.docs/tasks/206-session-scan-prefetch-anchor.md`

## What to build

让会话页接上后台缓存。`useSessionsQuery` 显式设置 `staleTime: 60 * 1000` 与 `refetchOnWindowFocus: false`；`sessionsApi.list` 增加 `force` 参数透传到 `list_sessions`；会话页刷新按钮以 `force = true` 调用；监听后端扫描更新事件后 `invalidateQueries(["sessions"])` 静默替换列表。全程不渲染加载、刷新或进度提示。

## Acceptance criteria

- [ ] `useSessionsQuery` 不再受全局 `refetchOnWindowFocus` 影响，窗口聚焦不触发重扫。
- [ ] 刷新按钮以 `force = true` 调用 `list_sessions`。
- [ ] 收到后端更新事件后列表静默替换，用户无需任何操作。
- [ ] 页面不渲染任何加载、刷新中或进度提示。
- [ ] 删除会话成功后列表不再显示已删项。
- [ ] `pnpm typecheck`、`pnpm format:check`、`pnpm test:unit` 通过。

## Blocked by

- `207-session-scan-cache-and-prewarm.md`
