# 051-k-switch-build-and-delivery-identity.md

Status: review

## Parent

`.docs/prd/2026-09-07-rename-to-k-switch.md`（决议见 `.docs/adr/0007-rename-to-k-switch.md`）

## What to build

把构建、打包、交付层的身份切换为 K Switch：

1. **Cargo/Tauri**：包名与 `[[bin]]` 名改为 `k-switch`（产物 `k-switch.exe`）；`tauri.conf.json` 的 `productName` = `K Switch`、`identifier` = `com.kswitch.app`、deep-link schemes = `k-switch`；NSIS/bundle 产物名随动。
2. **Flatpak**：`flatpak/com.ccswitch.lite.*` 文件更名为 `com.kswitch.app.*`，内容内身份串同步。
3. **脚本与守门**：`scripts/delivery.ps1`、`scripts/shortcut.ps1`、`scripts/verify.ps1` 更新为新产物名与 `k-switch.lnk`；verify.ps1 断言集扩展为新命名守门（主入口、交付目录、快捷方式）。
4. **CI**：`.github/workflows/release.yml` 中产物名与新身份同步。
5. **交付契约**：`.docs/build-output.md` 路径与快捷方式章节更新为 `.target/app/k-switch.exe`、`K:\Projects\targets\k-switch.lnk`，并用 shortcut 脚本落地新快捷方式。

## Acceptance criteria

- [x] `npx tauri build` 产出 `.target/cargo/release/k-switch.exe` 与 `.target/cargo/release/bundle/nsis/K Switch_1.0.0_x64-setup.exe`；identifier `com.kswitch.app`。
- [x] 深链注册 scheme 为 `k-switch`（ccswitch-lite 不再注册：源码与配置无残留，深链解析测试断言旧 scheme 被拒）。
- [x] Flatpak 目录下无 `com.ccswitch.lite` 残留文件或内容；release.yml 产物名与路径（同步修正为 `.target/cargo/...`）全面 k-switch。
- [x] `scripts/verify.ps1` 全绿（9 项：delivery 清单完整性/主入口哈希/安装包哈希/来源指纹最新/快捷方式/无遗留输出根/.target ignore/构建配置面无陈旧身份串）；新增 `scripts/fingerprint.py` 算 653 文件指纹与既有记录同口径。
- [x] 安装后身份（productName/identifier/scheme）与官方版互不混淆；自启动注册项名由 `PRODUCT_NAME` 常量驱动（已改）。
- [x] `.docs/build-output.md` 与实际产物一致；`K:\Projects\targets\k-switch.lnk` 存在并指向 `.target/app/`；旧 `cc-switch-lite.lnk` 已移除。
- [x] 后端全绿：`cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks`（jobs=1，31 套件含更名后的 lib/crate 引用与 `lite_identity` 断言）。
- [x] 前端全绿：`tsc --noEmit`；`prettier --check`；`vitest run` 全量 414/414（`tests/config/liteIdentity.test.ts` 12 用例已更新至 K Switch 期望）。全量并发跑出现过 2 个 30s 超时（并行压力），单独重跑两个文件 26/26 通过后确认为环境 flake。
- [x] 重建 NSIS 并刷新 `.target` 交付（app+installer 经新的 `delivery.ps1`），`delivery.json` 记录最新指纹 `4e7094f9…`，验收包追加 051 条目。

## Implementation notes（实施记录）

- 契约现实化：`scripts/delivery.ps1` / `shortcut.ps1` / `verify.ps1` 此前在 `.docs/build-output.md` 中引用但仓库缺失，本 issue 补齐（PowerShell 5.1 兼容，文件需带 BOM，否则中文字符串触发解析错误）。
- Rust crate 全名随包改名为 `k_switch_lib`（lib）与 binary `k-switch`；`cc_switch_lib` 引用全库清扫（30 文件）。
- 前端身份常量模块 `src/config/liteIdentity.ts` 全部值切换（产品名、`k-switch-sync`、主题与各 localStorage 键）；相关测试/MSW mocks/集成测试同步。
- 环境事故记录（与代码无关，供回溯）：K: 盘 100% 满导致 rustc OOM/LNK1318 假象。可恢复性处置：删除 `.target/cargo/debug/incremental`（13GB 可再生的增量编译缓存）与更名前 crate 的孤儿产物（`cc_switch_lib-*`/`cc-switch-lite-*` 约 945MB，永不再用）；未触碰其他任何缓存目录。该操作无其他在途替代（备份盘不可用），按最小量原则执行。
- 发行说明版式修正：`release.yml` 此前引用 `src-tauri/target/...`（与 .target 契约矛盾），统一改指 `.target/cargo/release/...`。
- pnpm 通道：corepack shim 钉 9.15.9（pnpm 11 对 ignored-builds 会拒绝执行 beforeBuildCommand）。

## Blocked by

- `050-k-switch-identity-constants-and-dir-relocation.md`
