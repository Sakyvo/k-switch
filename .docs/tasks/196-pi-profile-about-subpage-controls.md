Status: done

## Parent

`.docs/tasks/192-pi-profile-catalog-remote-source-anchor.md`

## What to build

把来源、节奏与逃生舱摆到用户面前：关于页 pi 子页表格上方加一条状态行与三个动作，用户在这里既能看懂「这张表现在是哪来的」，也能在远端出问题时一键退回内置。

- 状态行：生效来源（内置 / 远端）、条目数、上次成功拉取时间；失败时降级为一行简短错误（如「检查失败，沿用本地版本」），不弹窗、不打断。
- 动作：手动「检查更新」、「恢复内置版本」、自动更新开关（绑定 `piProfilesAutoUpdate`）。
- 「恢复内置版本」= 删除缓存与 meta、内存切回种子、关闭自动更新并提示可再开启。
- 新增命令 `restore_builtin_pi_model_profiles`；文案走中英日三语资源。

## Acceptance criteria

- [x] 子页状态行在三种情形下正确显示：仅有种子、缓存生效、检查失败（`PiModelProfilesSource.test.tsx` 覆盖远端/内置/失败三态，失败只降级一行文案）。
- [x] 三个动作都可达且互不遮挡；表格与首行分隔线行为不变（`AboutSection.test.tsx` 保持通过）。
- [x] 点「检查更新」后状态行按返回快照刷新（成功显示新时间/条目数，失败显示降级文案）。
- [x] 点「恢复内置版本」后：缓存文件与 meta 被删除、状态行来源变回内置、开关变为关闭（命令 `restore_builtin_pi_model_profiles` 同时写 `piProfilesAutoUpdate=false`）。
- [x] 开关切换写入设备级设置并持久化（经 `useSettingsForm` → `save_settings`）。
- [x] 中英日三语文案齐备，无硬编码中文（`settings.aboutLite.piProfiles*` 共 11 个新键）。
- [x] 前端 `npx tsc --noEmit` / `npx prettier --check src tests` / `npx vitest run` 全绿；后端检查全绿。
## 验证记录（2026-11-20）

- 状态行只依赖快照，不解析 HTTP；失败详情放 `title`，可见文案走三语资源。
- 状态行读取快照的副作用依赖已改为 `[]`，避免语言函数身份变化导致重复拉取。

## Blocked by

- `195-pi-profile-update-schedule-and-setting.md`
