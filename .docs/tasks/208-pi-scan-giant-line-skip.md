Status: done

## Parent

`.docs/tasks/206-session-scan-prefetch-anchor.md`

## What to build

压掉 pi 会话扫描的无效解析。`providers/pi.rs` 解析 head 行时，超过 16 KB 的行走轻量路径：只从该行取 `timestamp`，不做完整 `serde_json::Value` 解析。`session_id`、`cwd`、首条真人消息三者齐全后停止解析剩余头行，尾部时间戳仍由既有 tail 读取补齐。`SessionMeta` 各字段结果必须与改动前逐字段一致。

## Acceptance criteria

- [ ] 超过 16 KB 的行仍能贡献时间戳，且不被完整解析。
- [ ] `session_id`、`cwd`、首条真人消息齐全后不再解析后续头行。
- [ ] 用同一批 fixture 对比，`SessionMeta` 的 `session_id`、`title`、`summary`、`project_dir`、`created_at`、`last_active_at`、`source_path`、`resume_command` 与改动前逐字段一致。
- [ ] 畸形行、截断文件与不含 `session` 头的文件行为不变。
- [ ] pi 扫描耗时在真实目录上明显低于改动前基线（本机热缓存基线 2.45 s / 229 会话），实测数字记入卡片。
- [ ] `cargo fmt --check`、`cargo clippy -D warnings`、`cargo test` 通过。

## Blocked by

None - can start immediately.

## Result

本机实测（热缓存，`scan_sessions` 全 provider 一次）：

- 改动前基线：pi 2.45 s / 229 会话。
- 改动后：全 provider 合计 1.27 s，pi 230 会话；pi 单侧约 1.2 s，降幅约 50%。

实现细节：>16 KB 的头行只走 `lightweight_timestamp`（直接定位顶层 `timestamp`），不做 `serde_json::Value` 完整解析；`session_id`、`cwd`、首条真人消息齐全后，剩余头行也只补时间戳、不再结构解析。等价性由 `lightweight_timestamp_matches_full_parse`、`numeric_timestamp_is_extracted_without_full_parse` 与 `giant_tool_result_line_does_not_disturb_metadata` 覆盖。
