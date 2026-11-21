Status: review

## Parent

`.docs/tasks/192-pi-profile-catalog-remote-source-anchor.md`

## What to build

把整批改动串成一个可交付的 release 候选：跑齐前后端检查，按 `.docs/spec/build-output.md` 的唯一 release 入口构建，原子刷新 app 与 installer 交付，并给出可人工核对的验收清单。本卡是分发验收路径，不替代前面切片随实现应完成的行为测试。

## Acceptance criteria

- [x] 按 AGENTS.md 规定运行前端（typecheck / format / unit）与后端（fmt / clippy / cargo test）检查，区分本次回归与既有基线；本批真实失败必须修复。
- [x] 按 build-output 契约的唯一入口构建 release；原子刷新 `.target/.distribution/app/` 与 `.target/.distribution/installer/`，两者来源指纹一致，app 可执行文件哈希等于构建产物。
- [ ] 人工验收清单覆盖：全新数据目录首次启动的默认来源、手动检查更新的成功与失败态、关闭开关后自动路径静默、「恢复内置版本」后表格与开关状态、添加模型时预填值来自远端内容。
- [x] 构建失败不覆盖已有交付，不生成 debug 验收应用，不在 `.target/` 之外新增输出，不提交源码或 dev 目录。
- [x] 仅剩前台人工验收时保持 `review`，用户确认后才改为 `done`。

## 验证记录（2026-11-20）

- 前端：`npx vitest run` 157 文件 / 858 测试通过（退出码 0）；`npx tsc --noEmit` 无错；`npx prettier --check src tests` 仅剩 `tests/scripts/serve-provider-layout.mjs`（未跟踪的既有脚手架文件，本次未改动）。
- 后端：`cargo fmt --check` 通过；`cargo clippy --features test-hooks -- -D warnings` 通过；`cargo test --features test-hooks --lib` 1270 passed。
- 构建：`CARGO_BUILD_JOBS=1 npx tauri build --ignore-version-mismatches --bundles nsis` 成功（`Finished release profile in 9m 19s`，退出码 0）。
- 交付：`scripts/delivery.ps1` 依次刷新 app 与 installer（同指纹 `bfd8b8851df58375…`），`scripts/verify.ps1 -PrimaryEntry .target/.distribution/app/k-switch.exe` 全部通过——app 哈希/大小匹配、installer 哈希匹配、**来源指纹 current**、聚合快捷方式指向正确、无遗留输出根。
- 交付二进制内已含新命令 `get_pi_model_profiles_snapshot` / `refresh_pi_model_profiles` / `restore_builtin_pi_model_profiles` 与远端地址 `raw.githubusercontent.com/Sakyvo/k-switch-data`。

## 人工验收清单（保持 review 直到用户确认）

1. 全新数据目录首启：关于页 →「查看 pi 模型默认填入表」，状态行来源应为「远端版本」或「内置版本」，条目数 30，上次更新时间为当前。
2. 点「检查更新」：成功时时间刷新；断网或把 `data/pi-model-profiles.md` 改坏后点检查，应出现一行「检查失败，沿用本地版本」，表格仍可用。
3. 关闭「自动检查更新」后重启应用：不应发起自动请求（看日志无 `检查更新失败` 与远端请求）。
4. 点「恢复内置版本」：表格回到内置内容、开关自动变为关闭；`data/` 下 `pi-model-profiles.md` 与 `.meta.json` 消失。
5. pi 供应商「添加模型」输入 `gpt-6.2-sol`、`glm-5.3`、未列模型，预填值应与表格一致（远端生效时以远端表格为准）。

## Blocked by

- `193-pi-profile-catalog-loading-and-snapshot.md`
- `194-pi-profile-remote-fetch-and-validation.md`
- `195-pi-profile-update-schedule-and-setting.md`
- `196-pi-profile-about-subpage-controls.md`
- `197-remote-catalog-repo-and-ci.md`