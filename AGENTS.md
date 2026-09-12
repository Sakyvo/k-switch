# K Switch

## 项目定位

K Switch 是面向稳定供应商切换需求的 CC Switch 独立发行版（前身为 CC Switch Lite），以官方 3.15.0 为代码基线；版本于 2026-09-07 起以 K Switch 身份从 1.0.0 重新起算。
K Switch 可与官方版共存：应用身份与私有数据完全独立，只共同管理 Harness 实际配置。
领域术语与概念边界见 `CONTEXT.md`。

## 技术栈与结构

- 技术栈：React 18、TypeScript、Vite、Tauri 2、Rust、SQLite、pnpm、Cargo、Vitest。
- `src/` — 前端界面、状态、配置表单与 Tauri 命令调用。
- `src-tauri/src/` — 原生后端、持久化、Harness 配置写入、代理与系统集成。
- `tests/` — 前端单元测试和集成测试；Rust 测试与后端模块同置。
- `.docs/` — 产品需求、架构决策和可执行 issue。
- `.target/` — 唯一的项目生成输出根；Vite、Cargo/Tauri、Vitest 与 Flatpak 产物分别位于 `web/`、`cargo/`、`vitest/` 与 `flatpak/`。`src-tauri/gen/schemas/` 是 Tauri 固定生成位置的工具 schema 例外。

## 常用命令

- 安装依赖：`pnpm install`
- 开发运行：`pnpm dev`
- 构建：`pnpm build`；前端产物位于 `.target/web/`，Windows 可执行文件与安装包位于 `.target/cargo/release/k-switch.exe` 和 `.target/cargo/release/bundle/`。
- 覆盖率：`pnpm test:unit --coverage`；报告位于 `.target/vitest/coverage/`。
- 前端检查：`pnpm typecheck && pnpm format:check && pnpm test:unit`
- 后端检查：`cargo fmt --check --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`

## 常驻法则

- 只实现当前 issue 与 PRD 明确要求的范围；不要修改未涉及模块、顺手重构或同步其他上游功能。
- 始终以上游 3.15.0 为代码基线；只精选回移 PRD 或 issue 明确需要的 3.16.5 能力与安全修复。
- 改应用身份、存储位置、协议、端口或同步命名空间时，保持 K Switch 私有数据与官方版隔离；只有 Harness 实际配置共享。
- 处理 API key、token、账号或迁移数据时，不得写入日志、界面、错误详情或新增明文中间文件。
- 改 Codex 服务商切换时，保持 `auth.json` 与 `config.toml` 原子更新，并覆盖失败回滚测试。
- 改持久化 schema 时，同步新增迁移和旧 schema 兼容测试；遇到未知未来 schema 必须拒绝读取。
- 改 `src/` 后运行前端检查；改 `src-tauri/` 后运行后端检查。
- 改用户可见文本时，同步维护中文、英文和日文资源。
- 保留上游 MIT 许可证与归属，不把 K Switch 表述为官方 CC Switch。
- 不得在 `.target/` 之外新增项目可控的构建、测试、暂存或打包输出；聚合快捷方式 `K:\Projects\targets\k-switch.lnk` 指向 `.target/app/`。输出路径细则与快捷方式目标见 `.docs/spec/build-output.md`。

## 按需读取索引

- 看输出路径、交付目录、delivery 来源指纹或聚合快捷方式目标时，读 `.docs/spec/build-output.md`。

- 涉及领域术语、命名或概念边界时，读 `CONTEXT.md`。
- 实现或审核 K Switch 产品需求时，读 `.docs/prd/2026-07-15-cc-switch-lite.md`、`.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md` 与当前 `.docs/tasks/*.md`。
- 改应用身份、共存边界或代理接管时，读 `.docs/adr/0001-separate-app-shared-harness.md`。
- 改基线、精选回移或版本策略时，读 `.docs/adr/0002-base-on-3150-with-selective-backports.md`。
- 改通用配置档案、有效配置或保存事务时，读 `.docs/adr/0003-common-config-profiles-and-effective-config.md`。
- 改全局提示词读取、监听或保存时，读 `.docs/adr/0004-disk-files-are-the-prompt-source-of-truth.md`。
- 改 Skills/MCP 的发现、聚合、分发或删除时，读 `.docs/adr/0005-disk-discovery-for-skills-and-mcp.md`。
- 涉及更名身份、版本重起或数据目录搬迁时，读 `.docs/adr/0007-rename-to-k-switch.md`。
- 涉及 pi 接入、母配置（models.json）读写、供应商内模型测试时，读 `.docs/adr/0008-pi-models-json-disk-truth.md` 与 `.docs/prd/2026-09-07-pi-provider-management.md`。
- 更名批次的范围与交付面读 `.docs/prd/2026-09-07-rename-to-k-switch.md`。

## 优先级

1. 用户当前明确指令。
2. 更近目录的 `AGENTS.md`。
3. 本文件。
4. 本文件路由到的 `.docs/*.md` 细则。
