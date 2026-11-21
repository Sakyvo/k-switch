Status: done

## Goal

按截图调整 Codex 供应商表单的模型映射、默认兜底模型和配置管理布局。

## Requirements

- 供应商名称独占整行；base URL/API Key 双列且输入底部对齐；base URL 提示位于左列下方。
- `模型名称` UI 文案改为 `默认兜底模型`；内部 `modelName` 字段和数据结构保持兼容。
- 具体模型 placeholder（如 `例如: gpt-5-codex`）与下方说明移除。
- 模型映射在左侧；默认兜底模型与配置管理在右侧，配置管理为右列单列宽度。
- 模型测试配置保持现有行为。

## Testing

RED→GREEN：字段命名、模型 placeholder、双列布局与配置管理位置测试；全量前端门禁。
