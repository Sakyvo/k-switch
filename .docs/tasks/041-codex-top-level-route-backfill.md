Status: done

## Parent

.docs/prd/2026-08-21-common-config-source-of-truth-and-codex-route-backfill.md

## What to build

Codex 专属:修复 config.toml 顶层残留 `ModelProviderInfo` 字段(`base_url`/`experimental_bearer_token`/`wire_api`/`requires_openai_auth`/`request_max_retries`/`stream_max_retries`/`stream_idle_timeout_ms`/`name`/`env_key` 等)被误判为通用配置、导致路由面板为空的损坏数据。打开供应商时(后端读取路径),用 `toml_edit` 文本级把这些顶层字段移进 `[model_providers.<active>]` 表;active 缺失(无 `model_provider` 或指向保留 id)则创建 `[model_providers.custom]` 并设 `model_provider = "custom"`。归位幂等,写回 Lite DB 供应商记录,不写 Harness。

同时扩展 `routing_paths(Codex)` 把这些 `ModelProviderInfo` 字段声明为路由,作为防止未来再污染通用层的防御层。归位由独立的文本修复逻辑完成,routing_paths 扩展只负责分类判断(顶层出现时归路由,不进通用)。

> 后续调整（issue 047）：`request_max_retries`/`stream_max_retries`/`stream_idle_timeout_ms` 三键已改归通用层——上游 Codex 对顶层这三键静默忽略（无害惰值），归位回填不再挪动它们；本 issue 的 base_url 类归位与硬拒语义不变。以 047 文档为准。
>
> 再后续（issue 048）：三键的推荐归属改为「服务商通用档案」（合并进 `[model_providers.<active>]`），顶层保留仍合法但无效。以 048 文档为准。

本切片不动 Claude/Gemini(端点在 env 表内嵌套,无顶层错位)。

## Acceptance criteria

- [x] 打开一个顶层含 `base_url`/`experimental_bearer_token` 等 `ModelProviderInfo` 字段的 Codex 供应商,这些字段被移进 `[model_providers.<active>]`,顶层不再残留。
- [x] active `model_provider` 缺失时,创建 `[model_providers.custom]` 并设 `model_provider = "custom"`,归位后供应商立即可用。
- [x] active `model_provider` 指向保留 id(openai/ollama 等)时,同样创建 `custom` 表并指向它。
- [x] 归位幂等:对已归位的配置再次打开不重复改动。
- [x] 归位只写 Lite DB 供应商记录,不写 Harness。
- [x] `routing_paths(Codex)` 扩展后,顶层出现这些字段时 `split_provider_config` 把它们归路由,不进通用。
- [x] 后端测试覆盖:顶层字段归位、active 缺失创建 custom、保留 id 处理、幂等、routing_paths 分类。
- [x] 用户可见文案(若有)同步维护中文、英文、日文。(无新增用户可见文案)
- [x] 不改变后端分层合成/拆分核心语义;不写 Harness;不触碰 Claude/Gemini。

## Blocked by

None - can start immediately