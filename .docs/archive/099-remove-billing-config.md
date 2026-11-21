# 099-remove-billing-config.md

Status: done

Batch: [[008-provider-surface-trim-and-prompt-dirty-anchor]]

## Slice goal

供应商表单「计费配置」折叠块连代码拔除：`ProviderAdvancedConfig` 块、`ProviderForm` 的 pricingConfig state/脏比较/写入、`meta.costMultiplier`/`meta.pricingModelSource` 键全链移除，存量数据一次迁移清空。

## Notes

- 写入侧删除后，存量 providers.meta 的这两个键由版本化迁移做 JSON 重写清空（其余 meta 键原样保留），含旧数据兼容测试。
- `provider.rs` Meta 的 serde 字段删除（读旧快照测试同步清）；`src/types.ts` 与 `src/types/usage.ts` 中 `costMultiplier`/`pricingModelSource`/无引用类型残留一并清。
- 三语 `providerAdvanced.pricing*`/costMultiplier 等键删除。
- 与 proxy 的 `x-anthropic-billing-header` 剥离逻辑无关，不动。

## Test direction

迁移测试（meta 含双键 + 其他键 → 迁移后双键消失、其他保留）；表单保存载荷断言无计费键；高级区渲染断言无计费块。

## Acceptance

- [x] 编辑/新增表单高级区不再有计费配置块
- [x] 升级后存量供应商 meta 无 costMultiplier/pricingModelSource
- [x] grep 无残留（providerAdvanced.pricing、pricingModelSource、costMultiplier 在前端表单链）
- [x] 门户全绿
