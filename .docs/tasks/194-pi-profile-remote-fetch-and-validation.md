Status: done

## Parent

`.docs/tasks/192-pi-profile-catalog-remote-source-anchor.md`

## What to build

把远端拉取接上：按 spec 的 URL 顺序请求、带 ETag 条件请求、校验通过才落盘、成功后热替换内存目录，并暴露手动刷新命令。做完这一片，目录已经可以「点一下就更新」，只是还没有定时器。

- 主 URL raw，回退 jsDelivr；请求走 `proxy::http_client::get()`，超时 10 秒。
- 请求带 `If-None-Match: <meta.etag>`；304 只更新 `fetchedAt`，不重写正文。
- 响应必须通过 spec 的六条校验（schema 头、首行通用设置、keyword 小写升序、token 1024 倍数、thinking 五档、input 枚举）；任一不满足则整份拒绝、不落盘、保留现有生效目录。
- 成功时写正文 + meta（`schema` / `etag` / `fetchedAt` / `sourceUrl`），并立即替换内存目录。
- 新增 `refresh_pi_model_profiles` 命令，返回与快照同结构的结果，忽略 24h 窗口。
- 失败不重试，记 `warn` 日志，返回带 `error` 的快照，生效目录不变。

## Acceptance criteria

- [x] 首次拉取成功（无缓存）后，快照 `source` 为 `remote`、`lastFetchedAt` 非空，且 `pi_new_model_defaults` 使用远端内容（`valid_remote_content_replaces_catalog_and_records_etag` + `find_profile_uses_the_effective_catalog`）。
- [x] 第二次拉取返回 304 时正文不重写，`fetchedAt` 更新，`etag` 不变（`not_modified_keeps_etag_and_bumps_time`）。
- [x] 六类坏数据各有一个用例：schema 缺失、schema=2、token 非 1024 倍数、thinking 缺档、keyword 乱序、input 非法——全部断言「不落盘 + 生效目录仍是旧值 + 快照带 error」（`invalid_remote_content_is_not_applied` / `malformed_rows_are_rejected` / `future_schema_is_rejected`）。
- [x] 网络失败（连接拒绝/超时）记 `network_failure_is_reported_as_error`；主 URL 失败回退 jsDelivr 记 `refresh_falls_back_to_mirror_and_takes_effect_immediately`（注入 fetcher，断言回退成功且立即生效）；全网失败记 `refresh_keeps_effective_catalog_when_every_source_fails`。
- [x] 拉取成功后无需重启即可影响 `pi_new_model_defaults` 的结果（`replacing_the_effective_catalog_changes_defaults_without_restart` 与回退用例内的 `pi_model_profile_defaults` 断言）。
- [x] 手动刷新命令（`refresh_pi_model_profiles`）以 `force=true` 调用，忽略 24h 窗口与开关（`refresh_skips_request_inside_the_window_unless_forced` 断言自动路径 0 次请求、强制路径 >0 次）。
- [x] `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿。
## 验证记录（2026-11-20）

- 拉取与处置拆成 `fetch_text`（HTTP 细节）、`refresh_with`（注入 fetcher 的主体）与纯函数 `apply_attempt`（可采用性判定）；后两者是测试接缝，全套 17 个 Rust 用例零网络。
- 远端地址：`raw.githubusercontent.com` 主、`cdn.jsdelivr.net` 回退，均实测 200。

## Blocked by

- `193-pi-profile-catalog-loading-and-snapshot.md`
