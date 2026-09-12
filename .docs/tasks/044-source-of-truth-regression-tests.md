Status: done

## Parent

.docs/prd/2026-08-21-common-config-source-of-truth-and-codex-route-backfill.md

## What to build

为本次修复建立集成回归护栏,断言根因消除:通用配置不再错位、路由不再为空、存储配置只存路由、通用面板与档案一致。沿用上批 `ProviderFormSaveFidelity` 的 ProviderForm 提交出口 seam,新增编辑器通用面板数据源 seam。

## Acceptance criteria

- [x] Codex 用例:打开顶层含 `base_url` 的损坏供应商,路由面板含 `[model_providers.<id>]`,通用面板无 `base_url`;保存后存储配置只含路由。
- [x] Codex 用例:打开后不点保存即重开,顶层路由字段已归位写回(幂等)。
- [x] 通用面板用例(default):编辑供应商通用面板内容与「管理档案」default 一致;default 只读。
- [x] 通用面板用例(自建):选自建档案时通用面板可编辑并写回档案 content。
- [x] 剥离用例:保存带 profile 的供应商,存储配置无通用残留;无 profile 残留通用内容时存为自建档案。
- [x] 断言只针对外部行为(存储配置形态、通用面板显示内容),不触及归位/剥离内部实现。
- [x] 既有分层编辑器与 ProviderForm 测试继续通过,无回归。

## Blocked by

- `042-common-config-panel-profile-source.md`
- `043-save-strip-common-from-storage.md`