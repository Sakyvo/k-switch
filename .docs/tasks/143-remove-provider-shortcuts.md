Status: done

## Goal

移除供应商配置中的表单化快捷配置控件，只保留原始 JSON/TOML 手动编辑。

## Requirements

- 移除隐藏 AI 署名、Teammates、Tool Search、最大强度思考、禁用自动升级及同类 checkbox/select/快捷按钮。
- 保留原始配置编辑器与语法错误反馈。
- 已有配置键和未知字段不自动删除、不迁移；用户可在文本中手动查看修改。

## Acceptance

- 结构测试确认快捷控件不再渲染；已有原始键透传测试通过。
