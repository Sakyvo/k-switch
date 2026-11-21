Status: done

## Parent

005-portable-data-and-ui-unification-anchor.md

## What to build

Claude/Codex 供应商卡片的「复制」动作加确认弹窗,复用仓库现成 `ConfirmDialog`(带图标、destructive 语义与单一确认)。确认后才执行复制;复制出的供应商键仍保留 `copy` 后缀与既有的唯一键生成规则(冲突时追加序号)。

## Acceptance criteria

- [ ] 点卡片「复制」先出现确认弹窗,取消不产生任何改动。
- [ ] 确认后生成新供应商,键带 `copy` 后缀;同名冲突时沿用既有唯一键规则。
- [ ] 弹窗与 Codex/仓库其他确认弹窗风格一致(使用 `ConfirmDialog`)。
- [ ] 三语文案同步。

## Blocked by

None - can start immediately
