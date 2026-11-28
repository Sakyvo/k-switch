<div align="center">

<img src="src-tauri/icons/icon.png" width="120" alt="K-Switch logo" />

# K-Switch

**K-Switch like the Kaiserreich.**

只做切换，管好配置文件。

[![Latest release](https://img.shields.io/github/v/release/Sakyvo/k-switch?label=release&color=000000)](https://github.com/Sakyvo/k-switch/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-000000.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-000000.svg)](#下载)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-000000.svg)](https://tauri.app/)

[下载](#下载) · [为什么是 K-Switch](#为什么是-k-switch) · [pi](#pi-深度适配) · [快速开始](#快速开始) · [工作方式](#工作方式) · [FAQ](#faq)

[English](README.md) | 简体中文

</div>

> **第三方 fork。** K-Switch 是 [CC Switch](https://github.com/farion1231/cc-switch) 的第三方 fork 精简版，意在解决上游部分臃肿问题。它不是官方 CC Switch，也与上游维护者无隶属关系。上游为 MIT 许可，K-Switch 保留许可与归属。

## 只做切换

K-Switch 只做一件事：把你选择的供应商写进工具本来就在读的配置文件，让工具指向它。

正常路径是直连。不需要本地网关挡在 agent 和供应商之间。K-Switch 围绕供应商与配置文件组织，而不是围绕网关面板或 all-in-one agent 平台。

你的本地文件是唯一真相。K-Switch 直接写这些文件，不创建每个供应商单独的旁路配置文件，不另建第二棵配置树，也不维护会与真实文件漂移的影子副本。应用自身数据库只保存 K-Switch 状态；工具读取的文件仍然是权威来源。

<p align="center">
  <img src="assets/screenshots/main.png" alt="K-Switch 供应商列表" width="900" />
</p>

<p align="center"><sub>供应商列表。截图使用占位数据，不展示真实端点或密钥。</sub></p>

## pi 深度适配

pi 是 K-Switch 做得最深的一块。其他标签页管理的是供应商列表，pi 页面管理的是 pi 真正读取的那个文件：`~/.pi/agent/models.json`。

- **磁盘是唯一真相。** 供应商与模型直接读写 `models.json`，不把 pi 数据搬进 K-Switch 数据库。pi 自己、手工编辑或其他工具对文件的修改始终有效；K-Switch 监听文件变化并刷新页面。
- **忠实写回。** 供应商顺序、模型顺序与未知字段在保存后保持不变。写入是原子的；文件 JSON 损坏时进入带行列定位的修复视图，而不是直接覆盖。
- **完整模型编辑。** 每个模型可设置上下文窗口、最大输出、图像输入、推理、思考等级映射、显示名与额外 JSON；可从供应商拉取模型列表，也可在保存前单独测试某个模型。
- **模型画像。** 按模型 ID 预填上下文窗口、输出上限与思考等级的内置默认表，支持本机缓存与可选的每日更新检查。
- **请求头模板。** 可复用的非凭据请求头集合保存在 K-Switch 自己的数据目录，一键套用到任意 pi 供应商。
- **pi 提示词。** 直接编辑 `AGENTS.md`、`SYSTEM.md` 与 `APPEND_SYSTEM.md`。
- **兼容性开关。** 对 developer 角色、流式用量、reasoning effort、`store`、`finish_reason` 与 max token 字段名提供显式开关，另可用额外 JSON 覆盖表单未覆盖的字段。

K-Switch 不读取 pi 的 `auth.json`，也不写入 pi 的 `settings.json`；重命名命中 pi 的 `defaultProvider` 时只做提示。

这部分适配只作用于 pi：Gemini CLI、OpenCode、OpenClaw、Hermes、Claude Desktop 的交互逻辑没有改动。

## 为什么是 K-Switch

- **原生配置，不建旁路。** K-Switch 编辑每个工具本来就在读的文件，不存在需要同步的 `k-switch/providers/*.json` 目录。
- **一键切换。** 在窗口或托盘里选择供应商，改的是原生配置，不动你的工作内容。
- **分层配置。** 供应商路由、可复用的通用配置档案和有效配置分层保存，按顺序合成，并以事务方式写入。
- **Codex 原子切换。** `auth.json` 与 `config.toml` 同时更新，写入失败时回滚。
- **受保护迁移。** 从官方 CC Switch 实例做一次性、明确确认的迁移，迁移后不持续反向同步。
- **与 CC Switch 共存。** 应用身份与私有数据独立；两者仍然编辑同一份 Harness 原生配置。
- **跨平台。** Windows、macOS、Linux；安装版与便携版遵循同一套数据目录规则。

## 支持的工具

| 工具 | K-Switch 管理的内容 |
| --- | --- |
| **pi** | 一等适配：直接读写 `~/.pi/agent/models.json`，模型画像、请求头模板与提示词文件 |
| **Claude Code** | 供应商路由、模型角色与原生设置 |
| **Codex** | `auth.json` + `config.toml`、原子切换与菜单映射 |
| **Gemini CLI** | 供应商与模型配置 |
| **OpenCode** | 供应商配置 |
| **OpenClaw** | 供应商配置 |
| **Hermes** | 供应商配置 |
| **Claude Desktop** | 第三方供应商档案 |

每个工具都保留自己的配置位置。K-Switch 不会把这些文件搬进自己的数据目录。

## 下载

从 **[GitHub Releases](https://github.com/Sakyvo/k-switch/releases)** 获取最新构建。

| 平台 | 安装包 |
| --- | --- |
| **Windows** | `.msi` 安装版或便携 `.zip` |
| **macOS** | `.dmg` 或 `.zip` |
| **Linux x86_64** | `.AppImage`、`.deb` 或 `.rpm` |
| **Linux arm64** | `.AppImage`、`.deb` 或 `.rpm` |

如果本次 macOS 构建未签名，请在 Finder 中按住 **Control** 并点击应用，选择 **打开**，再确认一次 **打开**。这一步只适用于未签名构建。

发布产物由仓库的 release 工作流生成。如果某个平台暂时没有对应产物，可按下方步骤从源码构建。

## 快速开始

1. **安装**：从 Releases 下载对应平台的构建。
2. **添加供应商**：选择预设，或选“自定义”，填入端点和 API Key。
3. **切换**：选中供应商。K-Switch 会写入原生配置文件；只有当工具在启动时缓存配置，才需要重启工具。
4. **可选：使用通用配置档案**。把模型与行为设置收进一份可复用档案，需要时再应用为原生配置。

已经用过官方 CC Switch？在 K-Switch 里执行一次受保护迁移，确认扫描结果后，两个应用继续独立演进。

## 工作方式

```text
K-Switch 供应商卡片
        │
        │ 写入原生文件
        ▼
~/.claude/settings.json · ~/.codex/config.toml · ~/.pi/agent/models.json · …
        │
        │ 运行时读取
        ▼
Claude Code · Codex · Gemini CLI · OpenCode · OpenClaw · Hermes · pi
```

- **文件就是契约。** K-Switch 不会为了切换供应商，要求 agent 改去访问一个新的本地 API。
- **写入是显式的。** 只有切换、保存和应用档案这几个动作会触碰原生配置。
- **外部修改优先。** 你手动改过的原生文件仍然是唯一真相。
- **通用配置档案是 K-Switch 管理的模板。** 只有明确应用后，它才成为原生配置的一部分。

## 还包含

以下上游原生能力为需要的人保留，都不是完成一次基础切换的前提：

- **MCP 服务器**：从磁盘发现、检查，并按需显式分发到其他工具。
- **Skills**：从磁盘发现、检查，并按需显式分发到其他工具。
- **全局提示词**：编辑工具本来就在读的提示词文件；磁盘变更优先于编辑器草稿。
- **会话**：浏览本地会话历史，复制恢复命令。
- **可选本地代理**：只有你明确需要本地接管或故障转移时才启用，不参与正常切换路径。

## FAQ

**K-Switch 是网关吗？**

不是。切换就是一次直接的配置写入。可选本地代理用于接管与故障转移，但不是必需项，也不是产品主轴。

**K-Switch 会创建自己的供应商配置文件吗？**

不会创建每个供应商单独的旁路文件，也不会另建第二棵配置树。它写的是工具本来就在读的原生文件；K-Switch 自己的数据库只保存应用状态，不替代工具配置。

**可以和 CC Switch 一起用吗？**

可以。两个应用身份与私有数据独立，但会编辑同一份 Harness 原生配置；如果双方写同一个文件，以最后一次写入为准。

**K-Switch 的数据存在哪里？**

默认在程序同目录的 `data/`（macOS 为 `.app` 同级）。该位置不可写时回退到 `~/.k-switch`。工具的原生配置始终留在各自位置。

## 开发

```bash
pnpm install
pnpm dev       # Tauri 开发模式
pnpm build     # 构建
```

所有生成产物统一输出在 `.target/`。

## License

MIT。K-Switch 保留上游 CC Switch 的归属。详见 [LICENSE](LICENSE)。

credits: [linux.do](https://linux.do) community
