Status: anchor

## Problem

2026-10 模型换代引发的一组连锁维护，加一个磁盘现场暴露的合成缺陷：

1. **Codex 启动报错** `model_providers.custom: provider name must not be empty`：当前供应商 73m9 的库存基础配置缺失 `[model_providers.custom]` 的 `name` 键（连带缺 `wire_api` / `requires_openai_auth`），而 default 通用配置档案不含 `model_providers` 救不回来——毒库存 + 合成不兜底的组合缺陷（实证：`~/.codex/config.toml` 与健康供应商存储对照）。
2. **GPt-6/6.1 已发布**（models.dev 2026-10-02）：gpt-6-astra（9-04，最强，effort low..max）、gpt-6-sol/luna（9-22，含 none）、gpt-6.1-sol（9-29）——K Switch 各处仍预填 gpt-5.6-sol，且 Codex 全局默认模型下拉**不允许手动输入**。
3. **Claude 换代**：claude-opus-5-5（9-22）、sonnet-5-5、fable-5-1 已发布，路由 ID 与 ProviderPreset 默认仍指 4 系。
4. **数据目录残留**：`K:\K Switch\data\` 仍有 `cc-switch-lite.db`（旧名尸体）与 `.cc-switch\` 官方版子树，启动搬迁链未覆盖程序旁 data 层。
5. **官网链接化石**：076 的「存量手填 websiteUrl 优先」撞上域名搬家（73m9：0w0.hk→connet-z.com），表单已无手填入口，过期值无法修。

## Decisions

收敛于 2026-10-02 grill：

- **codex `[model_providers.*]` 写入链兜底**：合成有效配置时，段缺 `name` 自动填段名，连带补 `wire_api="responses"`、`requires_openai_auth=true`；不启动时主动重写磁盘（下次保存/切换自愈）。
- **Codex 全局默认模型**（CONTEXT.md 词条已改）：默认 `gpt-6-astra`（最新强大模型）；候选 `[gpt-6-astra, gpt-6.1-sol, gpt-6-sol, gpt-6-luna, gpt-5.6-sol]`；控件改可输入组合框；fallback 常量/provider.rs/表单/msw/i18n 全换名。
- **GPT 兼容面全收**：菜单映射显示名候选同补；schema.rs 定价行按 models.dev cost 实值；模型测试目标 codex 默认 `gpt-6-astra@low`；pi 画像目录（`src-tauri/pi-model-profiles.md`）加 gpt-6/6.1 行（ctx 272k=278528，thinking 恒等）。
- **Claude 换代**：Opus→`claude-opus-5-5`、Sonnet→`claude-sonnet-5-5`、Fable→`claude-fable-5-1`（路由 ID、ProviderPreset 默认含 Bedrock global 串）；Haiku 不动；三语 placeholder 换 `claude-opus-5-5`。Anthropic 全档含 max，pi 目录不加行（与默认全同）。
- **数据目录卫生**：仅当 `k-switch.db` 缺失而 `cc-switch-lite.db` 存在时改名接管；并存时旧件挪入 `backups\`（`cc-switch-lite-legacy-<ts>.db`、`.cc-switch-legacy-<ts>\`），备份永不被读取。
- **官网链接**：存量 `websiteUrl` 字段值迁移清空，渲染一律由 baseUrl 派生（Claude 不剥 /v1 照旧）；076 存量优先规则反转（不上 ADR，任务卡记录即可）。

## Out of scope

- 不做 codex 启动时主动磁盘修复；
- 不改 claude haiku 任何默认；不给 anthropic 模型加 pi 画像行；
- 不删 `K:\K Switch\data\backups\` 内历史备份（只新增留档）；
- 不改 pi 画像匹配语义。

## Testing strategy

- 084 的接缝 = codex 有效配置合成：向用例喂缺 `name` 的存储配置，断言写出段补齐三键；已有健康配置不受影响用例保留。
- 085/086/087 为枚举化断言：候选列表内容、常量产值、TOML/env 输出字面值（value-overlay 规则），覆盖面测试。
- 088 启动迁移用临时目录测试三态（仅旧名/并存/仅剩新名），按 tasks.md 用例表。
- 089 前端断言渲染值 + 后端迁移断言字段率。
