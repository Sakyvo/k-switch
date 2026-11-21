Status: done

## Parent

005-portable-data-and-ui-unification-anchor.md

## What to build

pi 供应商列表的拖拽改为复用 Codex/Claude 页面的「直接拖拽」实现:拖动结束即写盘,移除底部的「顺序已更改,尚未写入磁盘」确认条与暂存顺序态。排序语义不变(键序即供应商顺序,写回 `models.json`)。

注意移除当前实现中任何「诡异的跟踪」:即拖动期间的暂存/影子顺序状态与随之而来的确认/取消流程,一律不再保留。

## Acceptance criteria

- [ ] 拖动结束即调用重排命令写盘(组件测试断言无暂存步骤、无确认条)。
- [ ] 列表顺序与 `models.json` 键序一致;拖拽后立即持久化。
- [ ] 沿用与 Codex 页面相同的拖拽手感与把手位置。
- [ ] 不再出现「顺序已更改」相关文案与按钮;三语中相应键清理。
- [ ] 三语文案同步。

## Blocked by

None - can start immediately
