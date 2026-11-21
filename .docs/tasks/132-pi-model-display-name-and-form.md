Status: done

## Parent

`.docs/tasks/013-provider-form-and-brand-polish-anchor.md`

## What to build

精简 Pi 供应商表单并重排模型编辑：移除扩展 JSON 编辑区但保留未知字段透传；基础字段按 base URL/模型配置、API Key、API 类型、请求头/兼容性、Auth Header 布局；模型第一字段为原名 ID，显示名移入展开高级设置底部，空显示名动态跟随原名，已有显示名保留。

## Acceptance criteria

- [x] Pi 表单不再呈现扩展 JSON 编辑区，保存不会丢失未知 provider/model 字段。
- [x] Pi 基础字段和动态模型区按规格排列，左右标题对齐。
- [x] 模型原名 ID 可编辑并用于实际请求；显示名可选、空值回退原名。
- [x] 原名变更时空显示名仍跟随新原名，已有显示名不被覆盖。
- [x] Pi 模型编辑、序列化和表单测试通过。

## Blocked by

- `129-panel-width-and-column-alignment.md`
- `130-provider-config-entry-deduplication.md`
