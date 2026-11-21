Status: done

## Parent

005-portable-data-and-ui-unification-anchor.md

## What to build

重排 pi 供应商表单分区:把「自定义 Headers」「自动添加 Authorization: Bearer」「兼容性(compat 常用项)」「其余字段(JSON)」四块从左侧栏移到「模型配置」**下方**,整页变为上下两段——上方是名称/base url/API Key/API 类型等基础字段与模型配置,下方是这四块高级配置。字段本身与行为不变,只调整版式与阅读顺序。

同时把两处删除弹窗改为仓库现成的 `ConfirmDialog`(带图标、destructive 按钮,与 Codex 同族):删除供应商、删除模型。

## Acceptance criteria

- [ ] 上述四块渲染在「模型配置」之下(组件测试断言顺序)。
- [ ] 字段与行为不变;保存结果与改动前一致。
- [ ] 删除供应商与删除模型均使用 `ConfirmDialog`,带图标与单一确认语义,取消不产生改动。
- [ ] 三语文案同步。

## Blocked by

None - can start immediately
