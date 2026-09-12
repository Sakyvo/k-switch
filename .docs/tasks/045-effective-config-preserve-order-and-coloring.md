# 045-effective-config-preserve-order-and-coloring.md

Status: review

## Parent

.docs/prd/2026-08-23-effective-config-preserve-order-provenance-auth.md

## What to build

修复「保存后反复弹出『磁盘配置已被外部修改』」的反复提示与「编辑供应商-通用配置」与「管理档案-default」字段排序不一致两个问题,统一 TOML 序列化引擎读/写都用 toml_edit 保序(不再 toml::to_string_pretty 排序);同时让有效配置预览 config.toml 逐行携带来源着色(provenance 背景色)。

现状:`render_config_text`/「有效配置」序列化用 `toml::to_string_pretty`(BTreeMap 字母序),读/写路径序列化不一致,引发保存/读盘后的反复watch/重新加载;`codex_files` 的 config.toml 逐行 `EffectiveLine.source` 一律置 None,预览无背景着色。

修复:序列化合成统一用保序;config.toml 的每行 `EffectiveLine.source` 按 provenance(该键所在行来源于 routing/common/localRouteOverlay)映射着色。

## Acceptance criteria

- [x] Codex TOML 序列化读/写均保序(读盘 → 编辑器 → 写盘不再错序)。
- [x] 「管理档案」default 与「编辑供应商」通用配置面板显示顺序一致。
- [x] 保存后不再引发「磁盘配置已被外部修改」的重复提示(读写一致)。
- [x] 有效配置 config.toml 逐行 `EffectiveLine.source` 按来源着色(路由/通用/覆盖),routing 蓝/通用绿/覆盖黄正确渲染。
- [x] 后端测试覆盖:保序保存、provenance 行着色、无排序变化吃不下动态。
- [x] 既有 all:lib 测试 + layered/effective_files 集成不回归。

## Implementation notes

- 序列化引擎统一为 `toml_edit`(DocumentMut): `read_live_config`、`split_config_text`、`render_config_text`、`write_live_config`、Codex 有效配置预览都走同一引擎,插入序即输出序,不再有 toml::to_string_pretty 的字母序排序。
- 合成顺序与写入事务一致: routing → common(只补缺键) → localRouteOverlay(覆盖); `compose_layered_config` 与 `merge_config_text` 共享同一规则。
- 逐行 provenance 着色通过 `(表头前缀 + 键名)` 拼出的点号路径查询 `leaf_sources`,自动带上祖先回退(`model_providers.custom.base_url` → `model_providers.custom` → `model_providers`)。
- 前端保留 `localRouteOverlay` 的黄色背景渲染，并补充了 Codex overlay 着色测试。
- 驱动内另外一个回归: AddProviderDialog 在未显示 universal tab 的路径下未将 `onDirtyChange` 传递给 ProviderForm（问题 036 引入），导致带脏快讯时取消会直接保存而人不看到提示。本次补上该传递；此回归不在该 issue 的原本范围，但后端质量门把它暴露出来了。

## Blocked by

None。
