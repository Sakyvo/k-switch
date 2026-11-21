# 111-pi-speed-test-prefill-and-name-width.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

pi 表单「管理与测速」打开时，把当前填写的 `baseUrl` 作为候选列表第一项（复刻 `buildInitialEntries` 的实现语义——在当前已选中 URL 不在既有候选时把它放到最前）；同时把 Codex/Claude 编辑表单的供应商名称字段抬为整行。

## Acceptance criteria

- [x] pi 表单 `EndpointSpeedTest` 打开时，scroll候选列表第一项即当前 `baseUrl`（若非预设）。
- [x] 其余候选仍按原有顺序（去重）紧随；当前 `baseUrl` 为空时保持现状。
- [x] Codex/Claude 表单 `供应商名称` 整行（`col-span-2` 或对应 tailwind 写法）；其他表单未波及。
- [x] 门户：vitest 断言当前 baseUrl 位于候选首项；测试 codex/claude 名称字段 `col-span-2`。
