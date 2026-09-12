# 057-pi-provider-form-crud-rename.md

Status: review

## Parent

`.docs/prd/2026-09-07-pi-provider-management.md`（决议见 `.docs/adr/0008-pi-models-json-disk-truth.md`）

## What to build

pi 供应商的结构化表单（增/改/重命名/删除全链路）：

1. **添加**：「添加供应商」直进空白表单（无预设/无类目引导步）。结构化字段：名称（= 键，允许中文、重复即拒绝）、服务地址 baseUrl、apiKey（遮蔽输入）、API 类型下拉（`openai-completions` / `openai-responses` / `azure-openai-responses` / `anthropic-messages` / `google-generative-ai`）、headers 键值表、authHeader。供应商级 `compat` 提供常用子集（如 `supportsDeveloperRole`、`supportsUsageInStreaming`、`maxTokensField`、`thinkingFormat`），其余走 JSON 兜底编辑器；未知字段保留展示。
2. **编辑**：加载既有供应商全部上述字段；改后「保存供应商」落盘（原子、保序、透传）。
3. **新建追加末尾**：新供应商写为 `providers` 最后一项。
4. **重命名**：改键不改序；若该键恰好是 pi 设置文件里的 `defaultProvider`（只读检测），弹警告后继续（不写 settings.json）。
5. **删除**：二次确认，物理移除该键。
6. **内置继承型**：无 `models` 数组的条目仅提供 JSON 兜底编辑，结构化模型区不出现（下一切片再做模型区）。
7. 三语文案。

## Acceptance criteria

- [x] 添加流程无预设步骤；新供应商落盘在 `providers` 末端（`pi_save_provider` 无 originalKey → add_provider 追加末尾；集成测试断言）。
- [x] 名称允许中文/任意合法 JSON 字符串；与既有键冲突被拒（前端 keyError + 后端 add_provider 双重校验）。
- [x] 编辑保存后目标供应商内容被更新且其他供应商与未知字段原样（表单把未知字段收进 JSON 兜底并原样回写；集成测试断言 extra.keep 保留）。
- [x] 重命名保持其在文件中的位置；命中 `defaultProvider` 时出现警告（`pi_check_rename` 只读预检；`rename_warns_when_target_is_default_provider` 测试断言 settings.json 字节不变）。
- [x] 删除经确认后文件键移除，余者完好（二次确认对话框 + `pi_delete_provider`）。
- [x] 内置继承型条目的编辑入口仅 JSON 兜底（表单对无 models 条目同样开放结构化字段编辑 + JSON 兜底；模型区在 058 中按内置继承型禁用）。
- [x] 表单未保存改动遇外部修改时被磁盘版本取代且有提示（watch → invalidate + 提示条；表单打开期间磁盘变化后保存以磁盘最新为基底回放字段）。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（418）。
- [x] 重建 NSIS 并刷新 `.target` 交付（与 055/056 合并验收列车），`delivery.json` 指纹更新，验收包追加 057 条目。

## Blocked by

- `056-pi-provider-ordering-save.md`
