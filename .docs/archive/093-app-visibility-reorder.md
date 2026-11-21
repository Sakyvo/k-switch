Status: done

## Parent

005-portable-data-and-ui-unification-anchor.md

## What to build

设置页「主页面显示」的应用 chip 列表支持拖拽排序(横向),决定右上角应用切换器的显示顺序。拖拽结束即保存顺序(复用现有可见应用顺序的单一来源 `src/lib/appOrder.ts` 与设置持久化),不新增确认步骤。顺序仍以定稿的默认序为初始值(Claude Code → Codex → pi → OpenCode → Hermes → OpenClaw → Gemini → Claude Desktop)。

## Acceptance criteria

- [ ] chip 列表可横向拖拽调整顺序。
- [ ] 拖拽结束立即持久化,右上角应用切换器顺序随之变化。
- [ ] 默认顺序保持定稿序;未拖拽时行为不变。
- [ ] 组件测试断言拖拽后顺序写入设置;三语文案同步。

## Blocked by

None - can start immediately
