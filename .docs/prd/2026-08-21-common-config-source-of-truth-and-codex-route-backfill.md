# 通用配置数据源正本清源与 Codex 路由字段归位

## Problem Statement

用户在编辑供应商时,「通用配置」面板显示的内容与「管理档案」里的 `default` 通用配置不一致:前者多出 `base_url = "https://anewrouter.top/v1"` 等本应属于路由的字段,且「服务商路由配置」面板显示为空。`base_url` 错位到通用层、路由层为空,保存后配置损坏。

根因有二:① 编辑器的通用面板从不读取磁盘 `default` 实时视图(`readDefaultCommonConfig` 在前端从未被调用),只在供应商存储配置上拆分,而供应商存储配置可能含残留或损坏的通用内容,导致与读磁盘的「管理档案」显示不一致;② Codex 的 `base_url`/`experimental_bearer_token`/`wire_api`/`requires_openai_auth`/retry/timeout 等 `ModelProviderInfo` 字段不属于 `routing_paths`,一旦出现在 config.toml 顶层就被当作通用配置,但顶层放这些字段对 Codex 不生效(`deny_unknown_fields`),属于必须归位的损坏数据。

## Solution

正本清源:让编辑器的通用配置面板以所选档案为唯一数据源(`default` 读磁盘实时,自建档案读档案 content),路由面板仍读供应商存储配置的路由部分;`default` 在供应商表单内只读,自建档案可就地编辑;保存时从供应商存储配置剥离通用内容,只留路由(+ profile 引用)。Codex 额外做顶层路由字段归位:打开供应商时把顶层 `ModelProviderInfo` 字段移进 `[model_providers.<active>]`,active 缺失则创建 `custom` 表;扩展 `routing_paths` 把这些字段声明为路由,防止未来再污染通用层。

三 app 分层施治:通用面板数据源正本清源(default 只读、自建可编辑、保存剥离)三 app 通用;顶层路由字段归位与 `routing_paths` 扩展仅 Codex(Claude/Gemini 端点在 env 表内嵌套,无顶层错位可能)。

## User Stories

1. 作为用户,我希望在编辑供应商时看到的「通用配置」与「管理档案」里的 `default` 完全一致,以便不在两处看到互相矛盾的内容。
2. 作为用户,我希望 `base_url` 等端点/凭据字段永远不会出现在通用配置面板,以便通用层只含模型、MCP、审批等非路由项。
3. 作为 Codex 用户,我希望打开一个存储配置里顶层残留 `base_url` 的供应商时,这些字段自动归位到 `[model_providers.<id>]`,路由面板不再为空。
4. 作为 Codex 用户,我希望保存供应商时,通用内容不残留在供应商存储配置里,以便存储配置只含路由,与档案分工清晰。
5. 作为用户,我希望 `default` 通用配置在供应商表单内只读,改 `default` 必须进管理档案,以便不在保存供应商时意外改了全局 `default`。
6. 作为用户,我希望自建档案可在供应商表单内就地编辑,以便不切换到管理档案也能调整通用配置。
7. 作为用户,我希望从 `default` 衍生独立通用配置时,复制 `default` 为自建档案再引用,以便保持独立性。
8. 作为用户,我希望打开供应商时即使不点保存,已损坏的顶层路由字段也被静默归位写回,以便重开不再看到错位。
9. 作为用户,我希望路由字段归位后供应商立即可用(若缺失 `model_provider` 则自动创建 `custom` 表并指向它),以便不半损坏。
10. 作为用户,我希望无 profile 的供应商在保存时,其残留通用内容被存为自建档案并改引用,而不是污染全局 `default` 或丢失。

## Implementation Decisions

- **通用面板数据源正本清源(三 app)**:编辑器通用面板以所选档案为唯一数据源。`default` 读磁盘实时(`readDefaultCommonConfig`,此前前端从未调用);自建档案读档案 `content`。ProviderForm 通过 `useQuery` 获取 `list_common_config_profiles_live`(已带磁盘实时投影),按 `commonConfigProfileId` 取出 content,作为新的通用配置文本下推编辑器。路由文本仍来自供应商存储配置拆出的路由部分。
- **`default` 只读、自建可编辑(三 app)**:供应商表单内,选 `default` 时通用面板只读展示磁盘投影;选自建档案时通用面板可就地编辑,编辑写回该档案 content。路由面板始终可编辑,不受档案影响。从 `default` 衍生独立通用配置走已有的 `copyDefaultCommonConfigProfile` 入口。
- **`useLayeredConfig` 入参修正(三 app)**:`useLayeredConfig` 的 `common` 入参从 `split.common`(存储配置拆出的通用)改为 `profileCommon`(从 profile content 解析的对象);路由仍 `split.routing`。后端 `compose_provider_layered_config` 无需区分 default 与自建,统一合成。
- **保存剥离通用内容(三 app)**:保存供应商时,从供应商存储配置剥离通用内容,只留路由(`model_provider` + `model_providers.<id>`)+ profile 引用。后端 `normalize_provider_common_config_for_storage` 扩展承担剥离;剥离是幂等的(只删通用键,不动路由)。无 profile 且通用内容非空的供应商,保存时把残留通用内容存为自建档案并改引用它(不污染 `default`)。
- **Codex 顶层路由字段归位(Codex 专属)**:打开供应商时(后端读取路径),检测 config.toml 顶层出现的 `ModelProviderInfo` 字段(`base_url`/`experimental_bearer_token`/`wire_api`/`requires_openai_auth`/`request_max_retries`/`stream_max_retries`/`stream_idle_timeout_ms`/`name`/`env_key` 等),用 `toml_edit` 文本级移进 `[model_providers.<active>]` 表;active 缺失(无 `model_provider` 或指向保留 id)则创建 `[model_providers.custom]` 并设 `model_provider = "custom"`。归位幂等,写回 Lite DB 供应商记录,不写 Harness。复用 `codex_config.rs` 已有的 `toml_edit::DocumentMut` + `normalize_codex_*` 模式。
- **`routing_paths` 扩展(Codex 专属)**:Codex 的 `routing_paths` 扩展声明 `ModelProviderInfo` 字段为路由(顶层出现时归路由),作为防止未来污染通用层的防御层。归位由独立的文本修复逻辑完成,routing_paths 扩展只负责分类判断。
- **后端承担数据修复**:归位与剥离均放后端;前端不承担数据修复职责,只读后端结果。
- **Codex 官方依据**:`ModelProviderInfo` struct(`/openai/codex` 源码)定义 retry/timeout/端点/凭据/协议为 `[model_providers.<name>]` 内 per-provider 字段;顶层 `ConfigToml` 用 `deny_unknown_fields`,顶层放这些字段不生效。

## Testing Decisions

- **后端最高 seam**:`layered_config`(routing_paths 扩展、split 对顶层 ModelProviderInfo 字段的分类)+ `services/provider/live`(归位、剥离、profile 数据源剥离为自建档案)的单元测试。先例:`layered_config.rs`、`services/provider/{live,mod}.rs` 内联 `#[cfg(test)]` 模块,`codex_config.rs` 的归一化测试。
- **前端 seam**:`ProviderForm` 提交出口断言通用内容不残留、base_url 不进通用层(沿用上批 `ProviderFormSaveFidelity` 模式)+ `CodexConfigEditor` 通用面板数据源测试(读 profile 而非存储配置)。
- **仅断言外部行为**:测试驱动编辑/保存,断言保存后的存储配置形态与磁盘/档案一致性,不关心归位内部用 toml_edit 还是结构级。
- **归位幂等性**:断言对已归位的配置再次打开不重复改动。

## Out of Scope

- 不改变后端分层合成/拆分的核心语义(合成仍由 `compose_layered_config`,拆分仍由 `split_provider_config`),只扩展 `routing_paths` 与新增归位/剥离逻辑。
- 不改变各 app 保存切换事务规则与原子写;归位只改 Lite DB 供应商记录,不写 Harness。
- 不改变代理接管、本地路由临时覆盖、MCP/Skills 发现等既有机制。
- Claude/Gemini 不做顶层路由字段归位(端点在 env 表内,无顶层错位);只做通用面板数据源正本清源与保存剥离。
- 不新增「复制 default 为自建档案」入口(已存在 `copyDefaultCommonConfigProfile`);不改变管理档案 UI。

## Further Notes

- 与既有 issue 的关系:本修复是对 021/022/024/027 分层配置目录的收口——024 验收项「打开非活跃供应商时通用区显示最新磁盘内容」标记完成但实际未兑现(前端从未调用 `readDefaultCommonConfig`),本次真正接上。
- 符合常驻法则:改动收敛在 `layered_config`、`services/provider/{live,mod}`、`codex_config`、三个分层编辑器与 `ProviderForm`;不触碰未涉及模块。
- 用户可见新增文案(只读提示、归位说明)按常驻法则同时维护中文、英文、日文三种资源。
- 已更新 `CONTEXT.md`:扩展「服务商路由配置」(Codex ModelProviderInfo 表字段归属)、新增「档案就地编辑权」(`default` 只读磁盘投影、自建可就地编辑、复制衍生独立档案)。