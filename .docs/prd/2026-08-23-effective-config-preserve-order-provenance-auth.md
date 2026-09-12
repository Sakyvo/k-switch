# 有效配置保序、按来源着色与 Codex 凭据区块去重

## Problem Statement

用户在编辑 Codex 供应商报错:保存后反复弹「磁盘配置已被外部修改,已按磁盘版本刷新」;有效配置文件里 config.toml 没有按来源着色(应分 routing 蓝 / common 绿 / 本地覆盖黄);有效配置里 `auth.json` 卡与下方凭据编辑区重复显示 auth.json。根因有三:① 序列化进/出用不一样的排序歧义(读路径 `toml::to_string_pretty` 排序,写路径 `toml_edit` 保序)造成磁盘与编辑器看到的行序差距,触发循环外部修改提示;② `codex_files` 把 config.toml 每行 `EffectiveLine.source` 置 None,丢失了 provenance(来源)染色;③ EffectiveConfigPreview 与「Codex 凭据文件」编辑区同时显示 auth.json,重复。

保存时的「外部修改」提示显得是排序被写回磁盘(用户没动它却触发外部修改提醒),而一个重要细节——「管理档案」里的磁盘 default 内容与「编辑供应商」通用配置面板里的同一内容字段顺序不一致(重排)→ 两个面板看到不一致。

## Solution

收敛三个修复全部在内外层对齐:**保序**、**逐行按来源着色**、**auth.json 不重复出现**。质量目标:保存后看到的序列化内容与磁盘保持一致,并且不再出现「保存后 disk 被外部修改」;有效配置预览里同一字段生来一块背景(每个键对自己的来源路由/通用色);Codex 的 Thing 可编辑凭据区保留,有效配置预览中 auth.json 不再重复显示。

## User Stories

1. 作为 Codex 用户,我希望保存后能看到与磁盘一致、与原文件书写顺序一致的内容,以便不会反复收到「磁盘已被修改」的提示。
2. 作为用户,我希望打开「管理档案」与「编辑供应商」通用配置面板时看到的字段顺序一致,以便评估内容是否一致不会因排序而偏差。
3. 作为用户,我希望有效配置预览按来源着色:routing 兰/通用绿/本地覆盖黄,以便一采识别各键来自哪一层。
4. 作为用户,我希望 `auth.json` 不在有效配置预览和凭据编辑区重复显示,以便职责和边界清楚。

## Implementation Decisions

- **序列化保序(修根本问题)**:统一 Codex 的 TOML 序列化引擎读/写都用「保序」——`split_config_text`、`render_config_text`、`effective_files` 的 TOML 输出用 `toml_edit`(DocumentMut)保序生成而不是 `toml::to_string_pretty` 排序;保存写盘路径(已有 `toml_edit`)保持保序。这样读/写产生一致字节,消除「保存后外部修改」的反复提示,和「管理档案 vs 编辑供应商字段顺序不一致」。
- **Config.toml 逐行来源着色**:`codex_files` 与 `effective_files_from_layered` 改用按字段路由 common/overlay 返回逐行背景,不再把 `EffectLine.source` 置为 None:把 `compose_layered_config` 的 provenance 按叶子路径映射到每行 config.toml 的关键路径上,着色线为 effective_files 中的对应行。
- **Codex 有效配置移除 auth.json 卡片**:`codex_files` 不再返回 auth.json `EffectiveFile`(或有效管理的 code 代码块),凭据只在 `CodexAuthSection`(可编辑)地区出现;保持名称 Hop 一致(auth.json 内容归于凭据编辑区,不在有效配置预览重复)。
- **预览要点范围**:按 ADR 0003「TOML 有效配置跟踪供给/脱敏,不被撤换」,有效配置预览仍是规范化的原生文本,按序列化保序,只是一次提供行序权重来源着色。

## Testing Decisions

- **后端 seam**: `src-tauri/tests/effective_files.rs` + `src-tauri/tests/layered_config.rs`,断言「保序保留原键序」「config.toml 每行 EffectiveLine.source 携带来源着色」「Codex effective_files 仅含 config.toml,不含 auth.json 重复块」。
- **前端 seam**: `tests/components/EffectiveConfigPreview.test.tsx`,扩展按来源着色(路由蓝/通用蓝/覆盖黄)断言,新增「Codex 预览不显示 auth.json 重复卡」。
- **只断言外部行为**:从不读取 field 內部实现。

## Out of Scope

- 不改变后端 split/merge 核心语义和写盘 API。
- 不更改 credential 内容本身(只改展示)。
- 不调整 管理档案 与 编辑供应商 的通用面板数据源(021/024/042 已做)。

## Further Notes

- 与已有 issue 的关系:042 已完成「数据源正本清源」,本 PRD 完成该修复在 **序列化保序 + 来源着色 + 认证区块一致性** 上的最终收口。
- 与服务端字段相关:知只触及 `layered_config.rs` 序列化与 Codex 显示 Panvil 的境地 统一 TOML 序列化引擎。