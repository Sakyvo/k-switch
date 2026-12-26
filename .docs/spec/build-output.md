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
- `!delivery/app/` — 最新可运行交付（来自已声明的 release/package 入口），固定路径，普通更新时原子刷新。
- `.target/.rollback/app/` — 至多一个被本次刷新挤出的已受验版本，仅在手动验收未决期间保留。
- `!delivery/installer/` — 扁平化的发行安装包。
- `.target/delivery.json` — 独立证明 `app` 与 `installer` 交付来源的清单（schemaVersion=1），位于两个交付目录之外。

## 稳定缓存与验收输出生命周期

- `.target/cargo/` 的 `deps/`、`build/`、`incremental/`、`examples/` 是跨 issue 的稳定增量缓存，不是临时验收输出；threshold 举报或全量清理需单次项目级审批与重建成本估算。
- 验证输出按创建即分类：临时输出用完即删；同一 issue 仅保留仍有用的失败证据与最新通过证据，批次收尾时清理；跨批次基线提升到 `.target/` 之外的项目声明位置。
- `src-tauri/gen/schemas/` 是 Tauri 固定生成位置的工具 schema 例外，不在 `.target/` 收敛范围。

## Release / package 入口

- 本地 candidate release/package：`$env:CARGO_BUILD_JOBS='1'; pwsh -File scripts/build-release.ps1 -Mode candidate`；公开投影本地构建：`pwsh -File scripts/build-release.ps1 -Mode public-release -PublicBaseVersion <用户指定base>`。helper校验版本源一致并通过Tauri `--config` overlay映射；delivery script必须传入匹配的显式mode和projected productVersion。该命令不上传或发布。
  - 前端：`vite build` → `.target/web/`
  - 后端：Cargo release 编译 → `.target/cargo/release/k-switch.exe`
  - 打包：makensis 生成 NSIS 安装包；candidate filename 含 `base+revision`。
- GitHub Release workflow 是公开渠道：public tag 必须是 `v<release-version.json baseVersion>`，且必须与用户指定基础版本一致；矩阵 build 与 publish job 各自验证三个 candidate source一致，矩阵构建为每个 OS注入 base-only Tauri `--config` overlay，release assets/title使用由权威源解析的base-only版本。既有公开上传仅由用户显式 push tag触发；本地 public build与模式输入本身不上传。
- MSI 目标需联网下载 WiX 工具集，环境离线时跳过；NSIS 是默认并完整可用的安装包形式。

## 最小产品验收

- 后端：`cargo test --manifest-path src-tauri/Cargo.toml --features test-hooks`（全后台测试通过，当前 1525 passed）
- 后端质量门：`cargo fmt --check --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml --features test-hooks -- -D warnings`
- 前端：`npx vitest run`（受影响测试文件）+ `npx tsc --noEmit` + `npx prettier --check`
- 验收在后台跑（无需前台交互）；需要前台交互的人工验收项落到 review，不阻断构建。

## 产品版本与交付修订

- `release-version.json` 是 base/revision 的唯一权威源：`baseVersion` 由用户控制，`deliveryRevision` 由模型按全局版本序列在内容更新交付前递增。当前身份为 `1.0.1+6`；文件里不得自动生成/改写前缀或计数。
- `package.json`、`src-tauri/Cargo.toml` 与 `src-tauri/tauri.conf.json` 的 candidate version 当前仍是 `1.0.1+6` 并用于候选 `pnpm build`/普通产品信息；生成/投放流程须与 release-version source 做一致性核验，禁止各自独立决定版本。
- 版本源的长期历史：base `1.0.1` 首次内容交付 `+1`，其后依次交付 `+2`,`+3`,`+4`,`+5`；`+3` installer 按原名/hash 保留，当前源码候选为 `+6`。更早无后缀文件留在 `.target/legacy-installer/`，不重命名、不伪造历史修订。

- Candidate Tauri app metadata/About、Tauri updater `getVersion()`、panic crash log、Codex OAuth `client_version` 和 NSIS bundle filename 使用 `base+revision`；public-release仅投影为基础版本，Tauri config merge override作用于embedded PackageInfo、bundle product metadata与build.rs导出的 `K_SWITCH_PRODUCT_VERSION`。包名/identifier、应用数据目录、上游版本以及release artifact的产品名、平台名不变。
- Windows PE 可见版本：字符串 FileVersion/ProductVersion 跟随投影产品版本（candidate `base+revision`，public `base`；由 `build.rs` 把投影版本传给 tauri-winres 实现）；数值 DWORD 为三段 `base.X.0`（`1.0.1.0`），两种模式都不含 revision，符合 `K:/Projects/.docs/spec/release-version-modes.md` 的中性尾映射。
- GitHub Release public tag 应为 `v<baseVersion>` 且必须先与用户指定版本一致；现有公开 release workflow 上传/发布仍需人工授权，禁止本实现触发 tag push 或 workflow publish。candidate installer 与 public installer在 `!delivery/installer/` 并存并保留各自 provenance；新版本 app 仍只有 `!delivery/app/` 一份。
- revision 沿产品内容演进跨 base prefix 连续；失败构建未形成交付、相同 bytes 重发不增号；同内容 candidate→public 沿用 revision。构建 helper 不按目录/文件计数，不自动 bump、重命名或扫描安装器。详细共同规则及适用性见 `K:/Projects/.docs/spec/release-version-modes.md`。
- 当前交付状态（2026-12-25）：`!delivery/app/k-switch.exe` 为公开 `1.0.1`（来源修订 `+6`，来源指纹 `3d41c133…`，PE 字符串与 NSIS 元数据均为 `1.0.1`）；`!delivery/installer/` 并存候选 `+4`、`+5`、`+6` 与公开 `1.0.1` 安装器；公开 `1.0.1` 已发布为 GitHub Release `v1.0.1`。

## 主形态与 app 入口

- 主形态：单文件可执行 `.exe`（Tauri 自包含，前端资源内嵌，无 sidecar/resources 外挂）。
- app 交付主入口：`!delivery/app/k-switch.exe`
- app 交付刷新点：release 构建通过最小产品验收后，由 `scripts/delivery.ps1 -Kind app` 从干净暂存目录（`.target/.stage-app/` 或等价）原子刷新到 `!delivery/app/`。

## 交付目录与刷新点

- `!delivery/app/` — `delivery.ps1 -Kind app -Mode <candidate|public-release> -ProductVersion <源映射版本> -StagedDelivery <干净暂存目录含 exe> -PrimaryEntry k-switch.exe`
- `!delivery/installer/` — `delivery.ps1 -Kind installer -Mode <candidate|public-release> -ProductVersion <源映射版本> -StagedDelivery .target/cargo/release/bundle/nsis`；Tauri NSIS 原名应包含 K Switch 与产品映射版本（例如候选 `K Switch_1.0.1+6_x64-setup.exe`、公开 `K Switch_1.0.1_x64-setup.exe`）。
- 两者刷新前必须通过最小产品验收；`.target/delivery.json` app/installer records包含 source fingerprint、build mode、baseVersion、deliveryRevision、public/candidate productVersion、生成/验收命令及hash。新增 installer file receipt记录自己的版本模式和映射；候选与公开安装器共存，既有旧receipt保持原样不补伪造历史。

## 完整构建输入集（用于 delivery 来源指纹）

源 fingerprint 覆盖以下工程相对路径（不含 `.target/`、`.git/`、docs、tests）：

```
src
release-version.json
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
- 目标：项目 `!delivery/` 文件夹本身（打开即见全部交付形态）
- 由 `scripts/shortcut.ps1 -Mode create` 维护。

## 验证

- `scripts/verify.ps1 -PrimaryEntry !delivery/app/k-switch.exe` 校验：当前输入、清单文件集与哈希、主入口、交付目录、快捷方式、ignore 规则、活跃文档无陈旧输出指引。


## Candidate/public-release applicability
- Mode: `candidate+public`. 源版本分别同步于 package.json/Cargo.toml/tauri.conf.json；显式 candidate/public build identity、tag/assets/updater 和数值资源映射见 `K:/Projects/.docs/spec/release-version-modes.md`。Public tags 只能使用用户指定的 base version。
