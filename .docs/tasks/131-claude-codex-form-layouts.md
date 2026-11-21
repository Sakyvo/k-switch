Status: done

## Parent

`.docs/tasks/013-provider-form-and-brand-polish-anchor.md`

## What to build

按截图调整 Claude/Codex 表单字段、模型映射和列布局。Claude 移除档案旧入口后的剩余布局中，将“供应商配置/通用配置/有效配置”单列排列，压缩模型角色列并更新“实际请求/1M”文案；Codex 将模型菜单映射改名为“模型映射”、移除边缘卡片，并保持模型测试配置双列。

## Acceptance criteria

- [x] Claude 字段、模型映射列宽、1M checkbox、默认兜底模型和高级/测试配置布局符合规格。
- [x] Codex 旧档案视觉重复已由 130 移除，模型映射标题、容器和布局符合规格。
- [x] Claude/Codex 左右列标题横向对齐，窄屏可用且不改变保存数据语义。
- [x] 中英文日文文案、组件测试与受影响表单测试通过。

## Blocked by

- `130-provider-config-entry-deduplication.md`
- `129-panel-width-and-column-alignment.md`
