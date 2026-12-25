Status: anchor

## Parent

None - 会话历史列表的启动预扫描批次。

## Problem

会话历史列表当前只在用户点进页面时才发第一次 `list_sessions`，冷扫全部压在点击后的等待里。本机实测 pi 目录 229 个 jsonl、1.3 GB，热缓存单次扫描 2.45 s、7 线程并行总计 1.93 s；首次访问还要叠加冷盘与杀毒引擎开销，用户实际感受约 30 s。同时 pi 扫描器把 head 60 行共 81.7 MB JSON 全量解析成 `serde_json::Value`，其中 772 行是 16 KB 以上的巨型 `toolResult`，而扫描只需要 `session` 头的 `id`/`cwd`、时间戳与首条真人消息。全局 queryClient 还开着 `refetchOnWindowFocus`，每次窗口聚焦都会重扫一遍。

目标是启动时后台静默预热，让点进会话页变成瞬时，并顺带把单次扫描本身压下来。契约见 `.docs/spec/session-scan-cache.md`。

## Decisions

1. 缓存放 Rust 进程内 managed state，前端不持权威副本。启动预热不等同于把扫描挪到前端 `prefetchQuery`——那样仍受 `staleTime` 与窗口聚焦牵连。
2. `list_sessions(force)` 三态：新鲜直接返回；过期返回旧值并后台重扫、扫完 `emit` 更新事件；无缓存才等待。刷新按钮必须走 `force = true`，否则点击看不到变化。
3. 删除会话（单个与批量）成功后标记缓存过期，避免列表残留已删项。
4. 预热在 `setup` 后延迟 3 秒起后台线程，等首屏渲染完成，不与首帧抢 IO。TTL 60 秒。
5. 前端 `useSessionsQuery` 显式 `refetchOnWindowFocus: false`、`staleTime` 60 秒；加载与刷新全程静默，不加任何进度 UI。
6. pi 扫描器超长行只取时间戳、不做完整解析，且 `session_id`/`cwd`/首条真人消息齐全后停止解析剩余头行；`SessionMeta` 各字段结果必须与现状逐字段一致。

## Out of scope

- 不做持久化磁盘索引，进程重启后重新预热。
- 不做会话目录文件系统监听，外部变更靠 TTL 兜底。
- 不改 `load_messages`、消息可读投影、删除语义与恢复命令。
- 不改其他 provider 的扫描实现，也不动 `read_head_tail_lines` 的通用分块策略。

## Testing strategy

- **207**：Rust 单测覆盖三态（新鲜命中不重扫、过期先返回旧值并触发后台刷新、无缓存等待）与 `force = true` 强制重扫；删除后缓存标记过期；预热线程只在启动触发一次。用可注入的扫描函数替身计时并计数调用次数，不依赖真实会话目录。
- **208**：以构造 fixture 断言长行跳过与早退后 `SessionMeta` 全字段与旧算法逐字段一致；补一条超过阈值的巨型行 fixture 证明不做完整解析也能取到时间戳；人工基准对比改动前后 pi 扫描耗时。
- **209**：组件测试断言刷新按钮以 `force = true` 调用、窗口聚焦不触发重扫、收到更新事件后静默替换列表且不渲染任何加载提示。
- 全批门户：`pnpm typecheck && pnpm format:check && pnpm test:unit`；`cargo fmt --check && cargo clippy -D warnings && cargo test`。改动交付产物输入后按 `.docs/spec/build-output.md` 递增权威修订号并原子刷新 `!delivery/`。
