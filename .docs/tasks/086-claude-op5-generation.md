Status: open

## Parent

`.docs/tasks/005-october-maintenance-anchor.md`

## 说明

claude-opus-5-5（9-22，全档 effort 含 max）、claude-sonnet-5-5、claude-fable-5-1 已发布；K Switch 各处还在指 claude-opus-4-7 / sonnet-4-6 / fable-5。

## What to build

- **`src/config/claudeDesktopProviderPresets.ts`**：三语 「默认路由」从成形 `sonnet=claude-sonnet-4-6` → `claude-sonnet-5-5`、`opus=claude-opus-4-7` → `claude-opus-5-5`、`fable=claude-fable-5` → `claude-fable-5-1`、`haiku` 不动。
- **`src/config/claudeProviderPresets.ts`** 里 `ANTHROPIC_MODEL`、`ANTHROPIC_DEFAULT_OPUS_MODEL`、`ANTHROPIC_DEFAULT_SONNET_MODEL` 等默认迁移到 5-5 / 5-5 / 5-1；Bedrock 场景 `global.anthropic.claude-*` 带前缀同步。
- **`src-tauri/src/claude_desktop_config.rs`** 里 `OPUS_DEFAULT_ROUTE.route_id`、`SONNET_DEFAULT_ROUTE`（如果也是 4/6）同步到 5-5，改映射类断言。
- **i18n placeholder**：`addProvider.codex` / `modelList.modelIdPlaceholder` / `cc` 与 `en` / `ja` 的 `claude-opus-4-7` 换成 `claude-opus-5-5`。
- **模型测试目标**（streamCheckConfig）的 Claude 默认 **不动**（haiku 便宜档可控）。
- pi 画像目录不加 anthropic（全档恒等，与默认一致不入目录）。

## Acceptance criteria

- [ ] Claude Desktop 面板 新增供应商、改路由、domestic menu 路由 ID 期望 `claude-opus-5-5`。
- [ ] ProviderPreset 弹出的是新默认（opus=5.5 / sonnet=5.5 / fable=5.1），haiku 保持 4-5。
- [ ] i18n 三语 placeholder 不再出现 `claude-opus-4-7`、而是 `claude-opus-5-5`。
- [ ] 前后端检查全绿。

## Blocked by

- 无
