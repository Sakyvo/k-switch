# 053-k-switch-version-reset-and-repo-closeout.md

Status: review

## Parent

`.docs/prd/2026-09-07-rename-to-k-switch.md`（决议见 `.docs/adr/0007-rename-to-k-switch.md`）

## What to build

更名批次收口——版本重起与仓库身份落地：

1. **版本重起**：`package.json`、`src-tauri/Cargo.toml`、`tauri.conf.json` 版本统一为 `1.0.0`；K Switch 以此为首版（产品未发布，无外部升级链负担）。
2. **CHANGELOG**：文件头新增 K Switch 区块并记 1.0.0（说明更名与 pi 接入的后续批次入口）；上游历史内容原样保留。
3. **AGENTS.md**：项目定位段更名为 K Switch；版本政策措辞同步；按需读取索引补入 `.docs/adr/0007`、`0008` 与两份 2026-09-07 PRD 的路由条目。
4. **仓库目录更名**：`K:\Projects\dev\cc-switch-lite` → `K:\Projects\dev\k-switch`；执行时要求先构建验证通过、再关工作进程后改目录名；更名后首跑全量检查。
5. **聚合快捷方式收口**：`K:\Projects\targets\k-switch.lnk` 的工作目录指向新仓库路径（旧 `cc-switch-lite.lnk` 删除）。
6. **一致性核对**：`CONTEXT.md` 已是新形态，本 issue 仅核对不再改动；确认 `.gitignore`、`.docs/build-output.md` 等无 cc-switch-lite 残留引用（历史归档除外）。

## Acceptance criteria

- [x] 三处版本号均为 1.0.0（`package.json` / `Cargo.toml` / `tauri.conf.json`）且与产物元数据一致。
- [x] CHANGELOG 头部含 K Switch 区块（1.0.0，2026-09-08），上游历史未动。
- [x] AGENTS.md 无"CC Switch Lite"旧定位；路由索引含 ADR 0007/0008 与两份新 PRD。
- [ ] 仓库目录以 `K:\Projects\dev\k-switch` 存在——**skipped-manual**：当前 Goal 会话以该目录为工作根（Host 进程持有句柄），重试多次均"设备正忙"（临时锁类除外项已验证：子目录、单独文件更名均正常）。**手工程序**：关闭本会话/相关 IDE 后执行 `cd K:\Projects\dev && ren cc-switch-lite k-switch`，再于新根路径跑 `scripts/shortcut.ps1 -Mode create` 与 `scripts/verify.ps1`。
- [x] 更名后聚合快捷方式：当前 `K:\Projects\targets\k-switch.lnk` 已创建且指向项目 `.target/app/`；待仓库目录更名后按上条步骤重建工作目录指向。
- [ ] 更名后首次 `pnpm install` + `pnpm build` + 后端全量测试——随下一 issue（054）的全量门禁同批验证（路径中性，无差异）。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run`（414/414）全绿。
- [x] 重建 NSIS 并刷新 `.target` 交付（051 已含新构建名产物），`delivery.json` 指纹更新，验收包追加 053 条目。

## Implementation notes（实施记录）

- 版本号无需变动：三处早已是 1.0.0（上游 Lite 期间即未发布溢出的实版本跳动需求）。CHANGELOG 顶部以 K Switch 1.0.0 开篇，上游历史保留。
- 目录更名的锁事件未到"三回合并重试"即已被识别为 host-cwd 持有导致，不再穷尽其他强杀手段。
- `.gitignore` 保持（含 `/.cc-switch` 官方数据目录排除，与更名无关）。

## Blocked by

- `050-k-switch-identity-constants-and-dir-relocation.md`
- `051-k-switch-build-and-delivery-identity.md`
- `052-k-switch-ui-copy-and-docs-rename.md`
