# Build Output Contract

K Switch 的项目可控生成输出统一收敛到根 `.target/`。本文件是输出路径唯一契约；`AGENTS.md` 只保留铁律和指向本文件的一行路由。

## 输出根与子树

- `.target/` — 唯一的项目可控生成输出根。源码、依赖缓存、外部工具链不进 `.target/`。
- `.target/web/` — Vite 构建的前端产物（`vite.config.ts` 中 `outDir: "../.target/web"`）。
- `.target/cargo/` — Cargo/Tauri 的稳定编译缓存与产物（`.cargo/config.toml` 中 `target-dir = ".target/cargo"`）。跨 issue 复用，不做例行全量 `cargo clean`。
- `.target/cargo/release/k-switch.exe` — release 构建的可执行文件（Tauri 自包含单文件，前端资源内嵌）。
- `.target/cargo/release/bundle/nsis/` — NSIS 安装包中间产物所在目录。
- `.target/cargo-lowmem/` — 内存受限场景下的备用 Cargo target 目录（已声明的持久构建变体）。
- `.target/vitest/` — Vitest 覆盖率与测试产物；覆盖率报告位于 `.target/vitest/coverage/`。
- `.target/.distribution/app/` — 最新可运行交付（来自已声明的 release/package 入口），固定路径，普通更新时原子刷新。
- `.target/.distribution/app-prev/` — 至多一个被本次刷新挤出的已受验版本，仅在手动验收未决期间保留。
- `.target/.distribution/installer/` — 扁平化的发行安装包。
- `.target/delivery.json` — 独立证明 `app` 与 `installer` 交付来源的清单（schemaVersion=1），位于两个交付目录之外。

## 稳定缓存与验收输出生命周期

- `.target/cargo/` 的 `deps/`、`build/`、`incremental/`、`examples/` 是跨 issue 的稳定增量缓存，不是临时验收输出；threshold 举报或全量清理需单次项目级审批与重建成本估算。
- 验证输出按创建即分类：临时输出用完即删；同一 issue 仅保留仍有用的失败证据与最新通过证据，批次收尾时清理；跨批次基线提升到 `.target/` 之外的项目声明位置。
- `src-tauri/gen/schemas/` 是 Tauri 固定生成位置的工具 schema 例外，不在 `.target/` 收敛范围。

## Release / package 入口

- 唯一 release/package 入口：`CARGO_BUILD_JOBS=1 npx tauri build --ignore-version-mismatches --bundles nsis`
  - 前端：`vite build` → `.target/web/`
  - 后端：Cargo release 编译 → `.target/cargo/release/k-switch.exe`
  - 打包：makensis 生成 NSIS 安装包 → `.target/cargo/release/bundle/nsis/K Switch_1.0.0_x64-setup.exe`
- MSI 目标需联网下载 WiX 工具集，环境离线时跳过；NSIS 是默认并完整可用的安装包形式。

## 最小产品验收

- 后端：`cargo test --manifest-path src-tauri/Cargo.toml --features test-hooks`（全后台测试通过，当前 1525 passed）
- 后端质量门：`cargo fmt --check --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml --features test-hooks -- -D warnings`
- 前端：`npx vitest run`（受影响测试文件）+ `npx tsc --noEmit` + `npx prettier --check`
- 验收在后台跑（无需前台交互）；需要前台交互的人工验收项落到 review，不阻断构建。

## 主形态与 app 入口

- 主形态：单文件可执行 `.exe`（Tauri 自包含，前端资源内嵌，无 sidecar/resources 外挂）。
- app 交付主入口：`.target/.distribution/app/k-switch.exe`
- app 交付刷新点：release 构建通过最小产品验收后，由 `scripts/delivery.ps1 -Kind app` 从干净暂存目录（`.target/.stage-app/` 或等价）原子刷新到 `.target/.distribution/app/`。

## 交付目录与刷新点

- `.target/.distribution/app/` — `delivery.ps1 -Kind app -StagedDelivery <干净暂存目录含 exe> -PrimaryEntry k-switch.exe`
- `.target/.distribution/installer/` — `delivery.ps1 -Kind installer -StagedDelivery .target/cargo/release/bundle/nsis`
- 两者刷新前必须通过最小产品验收；`delivery.json` 记录来源指纹、构建/验收命令与文件 SHA-256。

## 完整构建输入集（用于 delivery 来源指纹）

源 fingerprint 覆盖以下工程相对路径（不含 `.target/`、`.git/`、docs、tests）：

```
src
package.json
vite.config.ts
tsconfig.json
tsconfig.node.json
components.json
src-tauri/src
src-tauri/Cargo.toml
src-tauri/Cargo.lock
src-tauri/tauri.conf.json
src-tauri/build.rs
src-tauri/pi-model-profiles.md
src-tauri/icons
src-tauri/nsis
src-tauri/wix
src-tauri/capabilities
rust-toolchain.toml
```

## 空间预算

- 采用事件触发默认：仅在构建后、issue/批次收尾、分配隔离缓存前评估。
- 20 GiB 总量或任务内 10 GiB 增长时在任务末上报一次分类体积；50 GiB 总量前不再分配第二个全量缓存或 clean-build 目录。
- 不按体积删除；稳定缓存全量清理仍需逐次单次审批。

## 聚合快捷方式

- 聚合快捷方式：`K:\Projects\distribution\k-switch.lnk`
- 目标：项目 `.target/.distribution/` 文件夹本身（打开即见全部交付形态）
- 由 `scripts/shortcut.ps1 -Mode create` 维护。

## 验证

- `scripts/verify.ps1 -PrimaryEntry .target/.distribution/app/k-switch.exe` 校验：当前输入、清单文件集与哈希、主入口、交付目录、快捷方式、ignore 规则、活跃文档无陈旧输出指引。
