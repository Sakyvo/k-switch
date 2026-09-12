# 046-codex-effective-config-dedupe-authjson.md

Status: review

## Parent

.docs/prd/2026-08-23-effective-config-preserve-order-provenance-auth.md

## What to build

去除 Codex 有效配置预览里重复的 auth.json 卡片。「有效配置 preview」对 Codex 只返回 config.toml 一个文件;auth.json 凭据内容由单独的「CodexAuthSection」(编辑 JSON 区域)担责。保留 `CodexAuthSection` 的凭据编辑职责不变。

修复:`codex_files`(在 layered_config.rs)不再产生 `auth.json` 的第二个 `EffectiveFile`;凭据编辑区保留。预览卡片列表里, Codex 仅有 `config.toml`。

## Acceptance criteria

- [x] Codex 有效配置预览仅含 `config.toml`,不含额外 `auth.json` 卡。
- [x] `CodexAuthSection` 仍是唯一的凭据编辑入口(明文读写一致)。
- [x] 后端/前端测试:Codex effective_files 返回只一个 card;Claude/Gemini 的预览不变(逐个返回各自文件)。
- [x] 前端测试断言:「auth.json」在预览区不再重复渲染;Codex 表情单仍照旧。

## Implementation notes

- `codex_files` 不再为 auth.json 生成第二个 `EffectiveFile`;有效配置只需 `config.toml`。
- `CodexAuthSection` 保持为唯一凭据编辑器;从 `codex_files`/`EffectiveConfigPreview` 去除 `auth` 参数(以免预览需要 auth 数据)。
- 后端 `effective_files`/`effective_files_from_layered` 去掉 `auth` 形参,原凭据部分由 `CodexAuthSection` 的明读写路径照管。
- 前端 `effectiveFiles`API、Codex 用例测试 (`codex_effective_files_split_into_config_toml_and_masked_auth_json`)、组件测试(「auth.json」卡不重复渲染)均已加入。

## Blocked by

None(可与 045 并行;二者互相不冲突——045 只调 config.toml 序号着色,046 只错 auth.json 去重)。
