Status: done

## Parent

`.docs/tasks/156-session-ui-polish-anchor.md`

## What to build

把会话管理页过滤菜单从手写 `SelectItem` 清单改为由 `src/lib/appOrder.ts` 的 `APP_ORDER` 派生，排除无会话能力的 `claude-desktop`，补齐 `pi` 与 `hermes`。现有各项显示文案保持不变（`Codex`、`Claude Code`、`OpenCode`、`OpenClaw`、`Gemini CLI`），新增项文案为 `pi` 与 `Hermes`。

## Acceptance criteria

- [x] 菜单按 `APP_ORDER` 顺序列出 `claude`、`codex`、`pi`、`opencode`、`hermes`、`openclaw`、`gemini`（`all` 置首）—— `getSessionProviderFilters()` 直接派生。
- [x] 不含 `claude-desktop`。
- [x] 每项图标经 `getProviderIconName` 解析，pi 与 hermes 图标可正常显示。
- [x] 选中 pi 或 hermes 时列表过滤生效（`useSessionSearch` 按 `providerId` 精确匹配，有 hook 测试）。
- [x] 派生逻辑有单元测试覆盖；无第二份手写 provider 清单。

## Blocked by

None - can start immediately
