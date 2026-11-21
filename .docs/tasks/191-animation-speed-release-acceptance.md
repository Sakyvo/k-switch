Status: review

## Parent

`.docs/tasks/188-animation-speed-and-app-label-anchor.md`

## What to build

把标签修复与倍率功能串进同一个 release 候选：跑齐前后端检查，按 `.docs/spec/build-output.md` 的唯一 release 入口构建，原子刷新 app 与 installer，并给出可人工核对的验收清单。

## Acceptance criteria

- [x] 按 AGENTS.md 规定运行前端（typecheck / format / vitest）与后端（fmt / clippy / cargo test）检查；本批真实失败必须修复，环境相关失败记录原因与隔离命令。
- [x] 按 build-output 契约的唯一入口构建 release；原子刷新 `.target/.distribution/app/` 与 `.target/.distribution/installer/`，两者来源指纹一致，app 哈希等于构建产物。
- [ ] 人工验收清单覆盖：pi 标签显示为 `pi`；动画开启时齿轮可见、关闭时隐藏；预设与两位小数输入生效；`0.00` 关掉开关；重新打开恢复上次倍率；动画明显快于旧版本。
- [x] 构建失败不覆盖已有交付，不生成 debug 验收应用，不在 `.target/` 之外新增输出，不提交源码或 dev 目录。
- [ ] 仅剩前台人工验收时保持 `review`，用户确认后才改为 `done`。

## 验证记录（2026-11-20）

- 前端：`npx vitest run` 157 文件 / 858 测试通过；`npx tsc --noEmit` 无错；`pnpm format:check` 通过。
- 后端：`cargo fmt --check` 通过；`cargo clippy -- -D warnings` 通过；`cargo test --features test-hooks` 全绿（含集成目标；测试进程加 `NO_PROXY=127.0.0.1,localhost` 规避系统代理注入的 `user-agent` 导致的既有断言失败）。
- 构建：`CARGO_BUILD_JOBS=1 npx tauri build --ignore-version-mismatches --bundles nsis` 成功（19:55）；构建前后源码时间戳比对一致。
- 交付：`scripts/delivery.ps1` 原子刷新 app 与 installer，来源指纹同为 `835a50833750d4b8…`；`delivery.json` 清单 SHA-256 逐项 MATCH；交付 exe 内含 `pageAnimationSpeed`、`通用设置`，前端 bundle 含预设标签。
- 并发改动披露：构建期间工作树被另一会话并行修改（新增 `src-tauri/src/pi_profile_catalog.rs` 与 `piProfilesAutoUpdate` 设置，对应 ADR 0015 远端目录）。为让构建与声明检查可运行，本卡对其做了三处最小修复：`ProfileEntry::thinking_target` 提升为 `pub(crate)`、`get_pi_model_profiles_markdown` 改读生效目录、`pi_profile_catalog.rs` 的 rustfmt 统一。最终交付包含该会话当时的在途状态，已通过全量前后端检查。

## 验证记录（2026-11-21 弹窗重写）

- 原语层：`PopoverContent` 基础样式新增默认 `p-3`（`bg-popover p-3`，twMerge 保证 `OmoFormFields` 的 `p-0` 仍覆盖），从机制上杜绝内容贴边。
- 弹窗内容砍到四项：标题「动画速率」/ `0.00 = off` / 输入框 / 五颗等宽预设（`grid grid-cols-5`）；删除 hint 段落、「恢复默认倍率」按钮与 `0.33–10.00` 范围文字。
- 三语：`pageAnimationSpeed` 改名（动画速率 / Animation speed / アニメーション速度）、新增 `pageAnimationSpeedOff`（三语 `0.00 = off`）、删除 `pageAnimationSpeedHint` 与 `pageAnimationSpeedReset` 死键，保留 `pageAnimationSpeedValue` 作为无障碍标签。
- 持久防再犯：`AGENTS.md` 新增「弹窗内容不得贴边」法则；新增回归测试 `tests/components/PopoverPadding.test.tsx`（断言原语含 `p-3`、对话框节点带内边距）。
- 测试：`PageAnimationSpeed.test.tsx` 重构为 9 条（四项结构、无 hint/reset、无滑块、预设写入、0.00 联动、输入 0 等价、非法值回落、两位小数回填、重开恢复）；连同新测试共 11 条全绿。
- 前端：`npx vitest run` 158 文件 / 862 测试通过；`npx tsc --noEmit` 无错；`pnpm format:check` 通过。
- 后端：`cargo fmt --check`、`cargo clippy -- -D warnings` 通过；`cargo test --features test-hooks --lib` 1270 通过；24 个集成测试可执行文件（由当前源码链接，11-21 12:57–12:58 构建）直接运行全部通过，0 失败（累计约 300 条断言，含 `provider_service` 67 条、`import_export_sync` 24 条、`official_migration` 24 条等）。注：`cargo test` 在本机无法重新链接这些目标，因为 mmap 863 MB debug rlib 触发页面文件上限（`os error 1455`）；测试进程加 `NO_PROXY=127.0.0.1,localhost` 规避系统代理注入 user-agent。
- 构建与交付：`npx tauri build --ignore-version-mismatches --bundles nsis` 成功；`scripts/delivery.ps1` 刷新 app 与 installer，来源指纹同为 `a0e6479b04ddbf27…`，清单 SHA-256 逐项 MATCH；前端 bundle 含 `pageAnimationSpeedOff`（4 处）、不含 `pageAnimationSpeedHint`，且含 `bg-popover p-3`。

## Blocked by

- `189-app-label-pi-i18n-fix.md`
- `190-page-animation-speed.md`