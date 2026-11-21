# 115-mcp-and-codex-i18n-parity-sweep.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

补齐 commonConfigProfiles 命名空间 zh/en/ja —all keys currently leaking raw key names; sweep source for any i18n raw-key fallouts (error function names) and bring them into parity.

## Acceptance criteria
- [x] `commonConfigProfiles` 命名空间三语完整（zh/en/ja）与渲染键一一对应。
- [x] 在 Claude/Codex 供应商配置档案截图中不再出现 raw key；Sweep 出的其他命名空间同步补齐。
- [x] vitest i18n parity 检验；检查所有使用 commonConfigProfiles 的组件渲染无 raw key。

