Status: done

## Goal

清理用户可见的具体模型名 placeholder 和对应说明。

## Requirements

- 移除 `例如: gpt-5-codex`、`Claude 3 Sonnet`、`Claude Opus 4.7` 等表单具体模型 placeholder。
- 同步移除这些字段下方专门解释预填模型的说明文字。
- 文案改为空 placeholder，不改为新的具体模型示例。
- 文档、测试 fixture、模型画像资料中的真实模型示例不改。
- 全库扫描确认用户可见表单无遗漏。

## Testing

RED→GREEN：placeholder 扫描与表单断言；三语 i18n JSON 校验；全量前端门禁。
