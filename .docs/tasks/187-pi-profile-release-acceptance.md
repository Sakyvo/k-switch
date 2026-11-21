Status: review

## Parent

`.docs/tasks/184-pi-profile-default-row-and-alphabetical-order-anchor.md`

## What to build

把本批数据、解析与界面改动串进同一个 release 候选：跑齐前后端检查，按 `.docs/spec/build-output.md` 的唯一 release 入口构建，原子刷新 app 与 installer 交付，并给出可人工核对的验收清单。本卡是分发验收路径，不替代前面切片随实现应完成的行为测试。

## Acceptance criteria

- [x] 按 AGENTS.md 规定运行前端（typecheck / format / vitest）与后端（fmt / clippy / cargo test）检查，区分本次回归与既有基线；本批真实失败必须修复。
- [x] 按 build-output 契约的唯一入口构建 release；原子刷新 `.target/.distribution/app/` 与 `.target/.distribution/installer/`，两者来源指纹一致，app 可执行文件哈希等于构建产物。
- [ ] 人工验收清单覆盖：About 表首行通用设置 + 分隔线、其余行字母序、GPT-6.2 与 MiniMax 新行、`添加模型` 输入 `gpt-6.2-astra` / `minimax-m3.1-flash` / 未列模型 的预填结果。
- [x] 构建失败不覆盖已有交付，不生成 debug 验收应用，不在 `.target/` 之外新增输出，不提交源码或 dev 目录。
- [ ] 仅剩前台人工验收时保持 `review`，用户确认后才改为 `done`。

## 验证记录（2026-11-19）

- 前端：`npx vitest run` 153 文件 / 825 测试通过；`npx tsc --noEmit` 无错；`pnpm format:check` 通过。
- 后端：`cargo fmt --check` 通过；`cargo clippy --features test-hooks -- -D warnings`（声明命令）通过；`cargo test --features test-hooks` 全绿（库测试 1252 + 全部集成目标，退出码 0，测试进程加 `NO_PROXY=127.0.0.1,localhost` 隔离系统代理注入的 user-agent）。
- 构建：`CARGO_BUILD_JOBS=1 npx tauri build --ignore-version-mismatches --bundles nsis` 成功（14:50）。
- 交付：`scripts/delivery.ps1` 原子刷新 app 与 installer，指纹 `cf8629b556c2fae5…`（两者相同），清单 SHA-256 与实体文件逐项 MATCH；`.target/.distribution/app/k-switch.exe` 与 `.target/cargo/release/k-switch.exe` 同为 `5b82b7ee2b4d883d…`。交付二进制内已包含新目录条目 `minimax-m3.1-flash`。

## Blocked by

- `185-pi-profile-catalog-default-row-and-sort.md`
- `186-pi-profile-about-separator.md`