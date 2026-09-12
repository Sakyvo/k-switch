# 050-k-switch-identity-constants-and-dir-relocation.md

Status: review

## Parent

`.docs/prd/2026-09-07-rename-to-k-switch.md`（决议见 `.docs/adr/0007-rename-to-k-switch.md`）

## What to build

把应用身份在后端常量层整体切换为 K Switch，并提供一次性数据目录搬迁：

1. **身份常量层**：`identity.rs` 全部产出切换——数据目录 `.k-switch`、数据库名 `k-switch.db`、WebDAV 默认根 `k-switch-sync`、Codex 模型目录文件名 `k-switch-model-catalog.json`、托盘 id `k-switch`、日志文件主干 `k-switch`、主题存储键 `k-switch-theme`。**例外保留**：默认代理端口 15731 与 Claude Desktop profile UUID 原值不动（ADR 0007）。
2. **Rust 侧散落身份串清扫**：`src-tauri/src` 内所有 `cc-switch-lite` / `ccswitch` 身份串（如自动启动注册项名、错误信息、内部标识）一并更名；grep 全空。
3. **一次性目录搬迁**：应用启动早于任何目录创建点执行——新数据目录缺失且旧数据目录（`.cc-switch-lite`）存在时原地重命名；两目录并存时不搬迁，返回"待用户选择"结果（前端提示择一，另一个不动）；仅新目录或双缺时无操作。搬迁不改写目录内任何数据（含存量 WebDAV 远端根字符串）。

## Acceptance criteria

- [x] Rust 单测逐项断言全部身份常量为 k-switch 形态；断言端口 15731 与 Claude Desktop profile UUID 保持原值。
- [x] 搬迁函数以注入路径 + 临时目录覆盖四态：双缺（无操作）、仅旧（重命名成功、内容字节一致）、并存（返回待选择且两目录不动）、仅新（无操作）。
- [x] 启动路径在数据库打开前完成搬迁（接入 setup 链中 `refresh_app_config_dir_override` 之后、`panic_hook::init_app_config_dir` 之前）；搬迁失败（含选择失败）有明确对话框/eprintln 错误而非静默双写。
- [x] 迁移后存量 WebDAV 根路径字符串原样保留（搬迁仅重命名目录，不改写任何内容；默认常量变化只影响新配置）。
- [x] `grep -r "cc-switch-lite\|ccswitch" src-tauri/src` 为空（例外：`identity.rs` 的 `LEGACY_APP_CONFIG_DIR_NAME` 常量、其对话框文案引用、官方实例身份 `com.ccswitch.desktop`）。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿（CARGO_BUILD_JOBS=1，lib+集成共 31 套件全绿，含更新后的 `lite_identity` / `instanceless_integration` 套件）；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（82 文件 / 414 测试；首次运行出现 3 个并发 flake，重跑全绿）。
- [x] 重建 NSIS 并刷新 `.target` 交付（`app` 与 `installer`），`delivery.json` 指纹更新（`5c7e144f…`，653 文件），验收包追加 050 条目。

## Implementation notes（实施记录）

- 代码期间发现并顺手修复 048 遗留缺陷：`destination_is_empty` 的默认档案白名单未包含当时新增的 `codex-provider-default`（供应商级 default 种子，属 CONTEXT.md「自动生成默认记录不影响空实例判定」），导致 `instanceless_integration` 4 测试失败。已补白名单（该问题在 048 review 批次内存在，未随 050 引入）。
- 决策：**Codex 供应商表 id `ccswitch` 保留不改**。它是写入共享 `config.toml` 的 `[model_providers.<id>]` 线格式身份，更名会破坏与官方实例共管同一 Harness 配置的兼容，且不在 ADR 0007 的身份清单内。
- 决策：`codex_config.rs` 的 `CC_SWITCH_LITE_CODEX_MODEL_CATALOG_FILENAME` 与 `identity.rs` 重复定义，改为 `pub use` 别名去重。
- 并存选择对话：用户选「是」时把已存在的新目录改名为 `.k-switch.replaced-backup-<ts>`（不删除）再迁入旧目录。
- 环境教训：本机 release/test 构建在并行或空闲内存低于约 4GB 时会 rustc OOM（`STATUS_STACK_BUFFER_OVERRUN`）；全部构建采用 `CARGO_BUILD_JOBS=1`，构建前确认空闲内存 ≥4GB。
- pnpm 不在 PATH：以 corepack 的 pnpm 9.15.9 垫片（`~/AppData/Local/pnpm-shim/`）解决；11.x 会因 ignored-builds 拒绝跑 beforeBuildCommand。
- 新增 `scripts/fingerprint.py` 计算交付指纹（sha256 over relpath+NUL+content，653 文件）。delivery/verify/shortcut 的 PowerShell 脚本在 051 补齐。

## Blocked by

None - can start immediately
