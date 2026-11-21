# 100-remove-claude-open-terminal.md

Status: done

Batch: [[008-provider-surface-trim-and-prompt-dirty-anchor]]

## Slice goal

claude 供应商卡片右下「打开终端」入口连代码拔除。

## Notes

- 拔除面：`App.tsx` claude 分支注入的 `handleOpenTerminal`、providers 卡片列表的 onOpenTerminal 传递、`ProviderCard` 的 onOpenTerminal 属性与按钮渲染、后端 `open_provider_terminal` 命令、`providersApi.openTerminal` 前端 API、三语 `openTerminal`/`terminalOpenFailed` 键。
- hermes 首次启动「打开终端并启动 hermes dashboard」是独立命令链，保留不动。

## Test direction

渲染断言：claude 卡片不出现打开终端按钮；grep 断言命令与 API 无引用残留。

## Acceptance

- [x] claude 卡片右下角不再有打开终端按钮（其他应用本就无此入口）
- [x] hermes启动弹窗流程不受影响
- [x] `open_provider_terminal` 命令与其引用消失
- [x] 门户全绿
