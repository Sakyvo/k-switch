Status: done

## Parent

`.docs/tasks/192-pi-profile-catalog-remote-source-anchor.md`

## What to build

把拉取接上节奏与开关：默认每天检查一次，可关闭，关闭后手动路径不受影响。

- 设备级设置项 `piProfilesAutoUpdate`（默认 `true`），四端同步：`src/types.ts`、`useSettingsForm` 归一化、Rust `AppSettings` 字段与默认值、中英日三语资源。
- 启动时异步检查：无缓存立即拉一次；有缓存且 `fetchedAt` 距今 < 24h 则跳过。
- 运行期复用既有 24 小时维护定时器再检查一次（不新增第二个定时器）。
- 开关关闭后，启动检查与定时器检查都不发请求；手动「检查更新」仍可用。

## Acceptance criteria

- [x] `piProfilesAutoUpdate` 在四端齐备，旧配置文件缺该键时按 `true` 处理（`pi_profiles_auto_update_defaults_to_true_for_old_files`）。
- [x] `fetchedAt` 在 24h 内时自动路径不发请求，超过 24h 才发（`fresh_window_follows_fetched_at` + `refresh(false)` 的窗口短路）。
- [x] 无缓存时首启立即发一次请求，不等 24h（`is_fresh(None) == false` → 不短路）。
- [x] 开关为 `false` 时自动路径完全静默（启动检查与每日定时器都先读开关），手动刷新仍成功。
- [x] 只存在一个周期性定时器（复用既有维护定时器），不新增并行循环。
- [x] 后端与前端检查全绿（见 193 的记录）。
## 验证记录（2026-11-20）

- 启动检查挂在 `lib.rs` setup 的异步任务；每日检查复用 `periodic_backup_if_needed` 的 24h 循环，未新增第二个循环。

## Blocked by

- `194-pi-profile-remote-fetch-and-validation.md`
