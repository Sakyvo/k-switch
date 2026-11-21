# 098-remove-provider-icon-picker-derive-official.md

Status: done

Batch: [[008-provider-surface-trim-and-prompt-dirty-anchor]]

## Slice goal

claude/codex （及所有应用）供应商表单的图标选择 UI 与 icon 存储链整体拔除；图标改为渲染时按 base url 推断：主机精确后缀 `api.anthropic.com` → `anthropic.svg`；`api.openai.com` → `openai.svg`；其余保持现有默认兜底。

## Notes

- 拔除面：`BasicFormFields` 顶部图标区与 IconPicker 对话框、`src/components/IconPicker*` 组件文件、`src/types.ts` 与 Zod `lib/schemas/provider.ts` 的 icon/icon_color 字段、`provider.rs` 对应字段、深链导入与预设载荷中的 icon/iconColor 参数、同步/导出载荷、三语 `providerIcon.*` 文案键。
- 推断收敛进 `ProviderIcon`（改为 `deriveIcon(baseUrl)` 提供项），卡片/表单/列表共用，无存储字段。
- 后端迁移：providers 表重建移除 icon/icon_color 两列的版本化迁移（schema 版本 +1），含「旧 schema 带列 → 迁移后读取正常」兼容测试；遵守`改持久化 schema 时同步新增迁移和旧 schema 兼容测试`法则。
- 存量自选图标不可恢复（已决策）。

## Test direction

迁移测试：建旧版表（含 icon 列与值）→ 迁移 → 列不存在、行保留、其余 meta/字段无损。前端：`deriveIcon` 矩阵（官方域命中/带端口/带路径/近似域不误判/空值）；表单渲染断言无图标区；保存载荷不含 icon 字段。

## Acceptance

- [x] 编辑/新增任一应用供应商：表单不再出现图标选择；卡片图标按 base url 自动呈现官方标识
- [x] 升级库后旧数据打开不报错、行数据完整
- [x] grep 确认 icon 链（picker/schema/命令/深链/同步）无残留引用
- [x] 前后端门户全绿
