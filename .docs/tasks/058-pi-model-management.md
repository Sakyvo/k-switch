# 058-pi-model-management.md

Status: review

## Parent

`.docs/prd/2026-09-07-pi-provider-management.md`（决议见 `.docs/adr/0008-pi-models-json-disk-truth.md`）

## What to build

供应商表单内的模型管理：拉取/手输/编辑/排序。

1. **模型区列表**：展示各模型的 id、name、input、reasoning、contextWindow、maxTokens；支持拖拽排序（排序随「保存供应商」一并落盘）。
2. **添加模型**：两路皆可——
   - **拉取**：点「拉取模型」按该供应商的 api 类型请求：`openai-*`（`Authorization: Bearer`，`GET {baseUrl}/models`）与 `anthropic-messages`（`x-api-key` + `anthropic-version`，同路径）；`google-generative-ai` 等其余类型给出"暂不支持拉取，请手动输入"提示。返回项进预选框，**按字母序排列**、可搜索、可多选（默认全不选或全选由现状权衡，倾向"全不选先勾选"——以确认框默认勾上**已选模型保持原状**，新拉取的全不选）。
   - **手动输入**：任意 id。
3. **Pi 模型初值注入**：从勾选框确认加入或手动回车的每个模型自动套用初值（`input:["text","image"]`、`contextWindow:1048576`、`maxTokens:131072`、`reasoning:true`、五档恒等 `thinkingLevelMap`），保存前可改。
4. **编辑模型**：结构化常用字段（id/name、api 覆盖、reasoning、thinkingLevelMap、input、contextWindow、maxTokens、cost）+ JSON 兜底（`samplingParams`、兼容项、headers 与未知字段透传）。
5. **删除模型**。
6. **去重**：按 id 去重（保留先到者），UI 中提示被跳过的重复项数。
7. 扩展现有模型拉取服务的纯函数覆盖：URL 候选、两种协议响应解析、字母序与去重。
8. 三语文案。

## Acceptance criteria

- [x] 拉取按钮按 api 类型分派正确（`pi_fetch_models`：openai 系走既有 Bearer 候选链；anthropic-messages 走 `x-api-key`+`anthropic-version` 新增的 `fetch_models_anthropic`，含解析与排序单测）；google 系出现明确提示（按钮禁用 + 文案）。
- [x] 预选框按字母序排序（后端排序 + 前端列表）、可多选；已存在 id 禁用勾选并标注（去重生效）。
- [x] 手动输入可添加任意 id（AddModelsDialog 手输字段）。
- [x] 新增模型落盘字段为 Pi 模型初值（`pi_new_model_defaults` 注入；`model_ops_flow` 集成测试断言初值形态），保存前每项可改（ModelEditDialog 结构化 + JSON 兜底）。
- [x] 模型可编辑结构化字段（structured JSON 块），JSON 兜底可编辑长尾字段，未知字段保存后原样（spread 合并 rest + structured）。
- [x] 模型数组顺序在文件内与 UI 拖拽结果一致（保存后）（dnd-kit 行内拖拽 → models 数组随「保存供应商」落盘；`pi_reorder_models` 命令备用）。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿（31 套件，含 anthropic 解析 2 个新单测）；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（418）。
- [x] 重建 NSIS 并刷新 `.target` 交付（与 059 合并验收列车），`delivery.json` 指纹更新，验收包追加 058 条目。

## Blocked by

- `057-pi-provider-form-crud-rename.md`
