Status: anchor

## Problem

K-Switch 1.0.0 准备发布到 GitHub Release，但当前面向外部的材料仍是上游 CC Switch 的叙述：README 以“独立发行版 + 全功能列表”呈现，日文 README 过期，截图还是旧版蓝色 CC Switch 界面，`docs/user-manual/*` 仍指向上游手册，`AGENTS.md` / `CONTEXT.md` 还被 Git 跟踪。这些内容会削弱“只做 switch、只负责配置文件管理、不引入重型模式”的定位，也会把本应留在本地的项目说明暴露到公开仓库。

本批次只做本地发布准备：把英文优先、中文手动跳转的 README 收敛成一套可审阅的发布文案，准备正式版 Release Notes 与工作流文案，并确保隐私文档不会进入提交。不上传、不推送、不打 tag。

## Decisions

- **语言与入口**：`README.md` 为英文默认版，`README_ZH.md` 为中文版并在顶部互相跳转；删除 `README_JA.md`，不做日文入口。
- **首屏**：黑白红 logo + `# K-Switch` + 口号 `K-Switch like the Kaiserreich.`；英文功能副标题 `Only the switch. Your config files stay yours.`，中文 `只做切换，管好配置文件。`。中文版保留英文口号原句，不翻译口号。
- **第三方 fork 披露**：hero 下方明确写明这是 CC Switch 的第三方 fork 精简版，意在解决上游部分臃肿问题，并非官方 CC Switch；保留上游 MIT 归属与链接。
- **主叙事**：K-Switch 是 switcher / 配置管理器，不是 gateway-first 路由器，也不是 all-in-one agent 平台。核心卖点是直接读写工具原本就在读的本地配置文件，不创建 per-provider sidecar 文件，不制造 shadow config tree。K-Switch 自身数据库只保存应用状态，不宣称“除配置文件外零存储”。
- **能力边界**：代理、MCP、Skills、Prompts、Sessions、pi 等上游原生能力保留，但只放在 `Also included` 简要列出，不参与主宣传；不点名 magpie，CC Switch 只出现在 fork 披露与上游归属中。
- **README 深度**：紧凑宣发版，约 150–220 行，包含定位、能力边界、支持矩阵、下载、三步上手、`Also included`、FAQ、License/attribution；不链接仍属上游的 `docs/user-manual/*`。
- **视觉**：使用用户提供的当前 K-Switch 截图原图；图中测试数据是刻意的隐私处理，不裁切、不伪造干净数据。删除 README 不再使用的旧 CC Switch 截图。
- **Release 元信息**：`v1.0.0`，标题 `K-Switch v1.0.0`，正式版而非 prerelease；Release Notes 英文在前、中文在后，包含 fork 披露、核心定位与下载矩阵，不写成长 changelog。
- **提交边界**：`AGENTS.md`、`CONTEXT.md` 从 Git 索引移除但保留本地文件；`CLAUDE.md` 继续忽略；三者都进入 `.gitignore`，确保后续不会被误提交。

## Out of scope

- 不创建 GitHub 仓库、不配置 remote、不 commit、不 push、不打 tag、不触发 CI。
- 不构建或上传安装包；README 的下载区只指向 GitHub Releases。
- 不移除代理、MCP、Skills、Prompts、Sessions、pi 等上游能力。
- 不刷新 `docs/user-manual/*`，不把上游手册改写成 K-Switch 手册。
- 不做竞品对比页，不改版本号，不改应用功能代码。

## Testing strategy

- **README 接缝**：以“读者第一屏能否回答这是什么、不是什么、文件写到哪里”为准；逐项检查语言跳转、fork 披露、支持矩阵、下载链接、无上游手册链接、无未使用的旧截图。
- **Release 接缝**：以工作流 YAML 可解析、版本号与 `package.json` / `tauri.conf.json` 一致、`prerelease` 为 `false`、正文同时含英文与中文为准。
- **隐私文档接缝**：以 `git ls-files` 不再列出 `AGENTS.md` / `CONTEXT.md` / `CLAUDE.md`，且本地文件仍存在为准。
- **最终验收**：`git status --short` 只出现本批预期改动；报告任何意外的已跟踪文件变更。文档批次以内容审阅和链接/索引一致性为主，不跑前后端代码测试。
