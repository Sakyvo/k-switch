Status: done

## Parent

.docs/prd/2026-08-21-common-config-source-of-truth-and-codex-route-backfill.md

## What to build

三 app 通用:保存供应商时从存储配置剥离通用内容,只留路由(`model_provider` + `model_providers.<id>` 等)+ profile 引用,兑现 ADR 0003「供应商只存最小路由配置 + 档案引用」。后端 `normalize_provider_common_config_for_storage` 扩展承担剥离;剥离幂等(只删通用键,不动路由)。

无 profile(`commonConfigProfileId = null`,即用 default)且存储配置残留通用内容非空的供应商,保存时把残留通用内容存为新的自建档案并改供应商引用它,不污染全局 `default`,不丢失内容。有 profile 的供应商直接剥离,通用内容由所引档案承载。

## Acceptance criteria

- [x] 保存带 profile 的供应商时,存储配置只留路由,通用内容被剥离。
- [x] 保存无 profile 且通用内容非空的供应商时,残留通用内容存为自建档案,供应商改引用该档案。
- [x] 保存无 profile 且通用内容为空的供应商时,不创建空档案。
- [x] 剥离幂等:对已剥离的存储配置再次保存不重复改动。
- [x] 剥离只改 Lite DB 供应商记录,不写 Harness(非活跃供应商不写 Harness;current+代理接管跳过提升)。
- [x] 后端测试覆盖:有 profile 剥离、无 profile 存为自建档案、空内容不建档案、幂等。
- [x] 不改变各 app 保存切换事务规则与原子写;不触碰 Claude/Gemini 之外的非分层 app。

## Blocked by

- `042-common-config-panel-profile-source.md`