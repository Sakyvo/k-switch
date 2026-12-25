# 会话扫描缓存契约

会话列表的扫描一次要读全部 provider 的会话文件。冷盘首访成本极高（pi 目录 1.3 GB / 229 个 jsonl），把它压在用户点进「会话历史」的瞬间不可接受。本文件是扫描缓存与刷新语义的唯一契约。

## 成本基线（本机实测，热缓存）

| provider | 会话数 | 扫描耗时 |
|---|---|---|
| pi | 229 | 2.45 s |
| codex | 70 | 235 ms |
| claude | 3 | 14 ms |
| opencode / openclaw / gemini / hermes | 0 | <1 ms |
| 7 线程并行总计 | 302 | 1.93 s |

pi 占绝对主导。首次访问的冷盘成本远高于上表，`~/.pi/agent/sessions` 目录树 1.3 GB、229 个文件分布在 48 个目录，首次打开还要过杀毒引擎。任何把扫描放回点击路径的改动都会退回到数十秒等待。

## 缓存模型

进程内单一缓存：`(Vec<SessionMeta>, 完成时刻)`，由 Rust managed state 持有。前端不持有权威副本。

`list_sessions(force: bool)` 三态：

1. **缓存新鲜**（TTL 内）→ 直接返回缓存，不触盘。
2. **缓存过期** → 立即返回旧值，同时后台重扫；扫完 `emit` 更新事件，前端静默替换列表。
3. **无缓存** → 等待扫描完成后返回（只在启动预热尚未跑完时出现）。

`force = true`：跳过缓存判定，同步重扫并等待，然后写回缓存。会话页的刷新按钮必须走这条路径，否则点击后拿到缓存、界面上看不出任何变化。

参数：

- **TTL 60 秒**。
- **预热延迟 3 秒**：`setup` 之后起后台线程，等首屏渲染完成再扫，不与首帧抢 IO。
- **长行阈值 16 KB**：与 `read_head_tail_lines` 的分块尺寸一致。

## 失效

- `delete_session` / `delete_sessions` 成功后必须标记缓存过期，否则列表残留已删项。
- 会话文件的外部变更（其他 CLI 在同一目录写入）靠 TTL 兜底，不做文件监听。

## 前端约定

- `useSessionsQuery`：`staleTime` 60 秒，`refetchOnWindowFocus: false`。

  全局 queryClient 开着 `refetchOnWindowFocus`，若不显式关闭，每次窗口聚焦都会整份重扫。
- 加载与刷新全程静默：不出现「后台刷新中」提示、不阻塞页面渲染。
- 监听后端更新事件后 `invalidateQueries(["sessions"])`，用缓存值重新渲染。

## 扫描器提速（pi）

`providers/pi.rs` 的扫描只需要 `session` 头里的 `id` / `cwd`、时间戳和首条真人消息，不读正文。

- 超过阈值的长行只取 `timestamp`，不做完整 `serde_json::Value` 解析。实测 head 60 行共 81.7 MB，其中 772 行是 16 KB 以上的巨型 `toolResult`；跳过它们后降到 27.1 MB。
- `session_id`、`cwd`、首条真人消息三者齐全后停止解析剩余头行，尾部时间戳由已有的 tail 读取补齐。
- 该优化不得改变任何 `SessionMeta` 字段结果：同样的文件必须产出同样的 `session_id` / `title` / `project_dir` / `created_at` / `last_active_at` / `resume_command`。

## 不做什么

- 不做持久化磁盘索引；进程重启后重新预热。
- 不做文件系统监听。
- 不给会话页加任何加载或进度 UI。
