# 008-provider-surface-trim-and-prompt-dirty-anchor.md

Status: anchor

## Problem

本轮收敛五处供应商界面与提示词的长期赘肉/瑕疵：图标选择与计费配置是用户从未需要的上游残留，"连代码拔起"而非隐藏；claude 卡片"打开终端"是低频偶用入口；提示词面板把 CRLF 磁盘文件的行尾差当成脏；设置页缺 pi 配置目录入口。统一清拔 + 修复 + 补齐。

## Decisions

- 图标：彻底删除 icon/icon_color 字段与存储（Q1=A，含 SQLite 列移除迁移 + 旧 schema 兼容测试）；渲染实时按 base url 精确主机匹配 `api.anthropic.com`→`anthropic.svg`、`api.openai.com`→`openai.svg`，其余走既有默认兜底。深链/同步/导出/预设中的 icon 参数同步拔除。
- 计费：删除 ProviderAdvancedConfig 计费块与全链 state/校验/写入；`meta.costMultiplier`/`meta.pricingModelSource` 由一次性迁移从存量 meta JSON 清除；provider.rs Meta serde 字段与 usage 类型残留一并清。
- 打开终端：claude 卡片入口 + `handleOpenTerminal` + `open_provider_terminal` Tauri 命令全链删除；hermes dashboard 启动流程独立保留。
- 提示词脏位：读测快照统一 LF 归一下发；保存检测目标文件主导行尾（无文件默认 LF）落盘，快照返回仍为 LF；dirty = 归一形态比较（ADR-0004 磁盘真相不变——磁盘字节仍按原行尾写回）。
- pi 配置目录：只读展示 + 打开目录，无覆盖/浏览/重置能力；高级页 DirectorySettings 插在 gemini 与 opencode 之间，关于页「本地路径」区同样新增。
- 完成后按新常驻法则重建安装包并刷新 `.target/app/`、`.target/installer/`。

## Out of scope

- hermes「打开终端并启动」流程。
- 图标 svg 资产本身的增删（仅移除引用链）。
- 非本批范围的表单/卡片视觉一致性调整。
- 迁移不触碰其他 meta 键（`usage_script` 已于 0010 清完）。

## Testing strategy

- 前端 vitest：表单渲染不再出现图标区/计费块/终端按钮；`deriveIcon` 主机匹配矩阵；PromptPanel CRLF 夹具「零改动不弹脏」；设置两处 pi 行渲染与打开调用。
- Rust：迁移测试（旧 schema 含 icon 列/meta 计费键 → 迁移后列消失且键清空、其余键保留）、prompt_files 行尾往返测试。
- 全量门户：`pnpm typecheck && pnpm format:check && pnpm test:unit` 与后端 fmt/clippy/test。
