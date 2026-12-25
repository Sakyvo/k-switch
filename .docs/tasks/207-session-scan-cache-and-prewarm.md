Status: done

## Parent

`.docs/tasks/206-session-scan-prefetch-anchor.md`

## What to build

给会话扫描加进程内缓存与启动预热。新增 managed state 存 `(Vec<SessionMeta>, 完成时刻)`；`setup` 之后延迟 3 秒起后台线程扫一次。`list_sessions` 改为接受 `force: bool` 并按三态返回：TTL（60 秒）内直接返回缓存；过期时立即返回旧值并派生后台重扫、扫完 `emit` 更新事件；无缓存时等待扫描。`delete_session` 与 `delete_sessions` 成功后标记缓存过期。

## Acceptance criteria

- [ ] 缓存新鲜时 `list_sessions(force = false)` 直接返回且不触发任何扫描。
- [ ] 缓存过期时 `list_sessions(force = false)` 立即返回旧值，后台重扫完成后发出更新事件，再由下一次调用看到新值。
- [ ] 无缓存时 `list_sessions` 等待扫描完成后返回。
- [ ] `list_sessions(force = true)` 跳过缓存判定，同步重扫并写回缓存。
- [ ] `delete_session` 与 `delete_sessions` 成功后缓存被标记过期。
- [ ] 启动预热只在 `setup` 后触发一次，延迟 3 秒，失败不阻塞应用启动。
- [ ] 缓存与预热不改变任何 `SessionMeta` 字段值；现有会话扫描与删除测试全部保持通过。
- [ ] `cargo fmt --check`、`cargo clippy -D warnings`、`cargo test` 通过。

## Blocked by

None - can start immediately.
