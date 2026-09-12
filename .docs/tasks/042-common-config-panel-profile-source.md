Status: done

## Parent

.docs/prd/2026-08-21-common-config-source-of-truth-and-codex-route-backfill.md

## What to build

三 app 通用:正本清源编辑器通用面板的数据源。当前编辑器只在供应商存储配置上拆分(split.common),从不读磁盘 `default` 或档案 content,导致与「管理档案」显示不一致。改为以所选档案为通用面板唯一数据源:`default` 读磁盘实时(`readDefaultCommonConfig`,此前前端从未调用),自建档案读档案 `content`。ProviderForm 通过 `useQuery` 获取 `list_common_config_profiles_live`(已带磁盘实时投影),按 `commonConfigProfileId` 取 content 下推编辑器;路由文本仍来自供应商存储配置拆出的路由部分。

`default` 在供应商表单内只读(防止就地编辑产生全局副作用),编辑 `default` 收归管理档案;自建档案可在表单内就地编辑,编辑写回该档案 content。从 `default` 衍生独立通用配置走已有的 `copyDefaultCommonConfigProfile`。`useLayeredConfig` 的 `common` 入参从 `split.common` 改为 `profileCommon`(从 profile content 解析的对象),路由仍 `split.routing`。

## Acceptance criteria

- [x] 编辑供应商的通用面板内容与「管理档案」所选档案内容一致(default=磁盘实时,自建=档案 content)。
- [x] `default` 档案时通用面板只读,不可就地编辑;自建档案时可就地编辑并写回档案 content。
- [x] `useLayeredConfig` 的 `common` 入参为 `profileCommon`(从 profile content 解析),而非 `split.common`。
- [x] 路由面板仍读供应商存储配置的路由部分,不受影响。
- [x] 外部修改磁盘 default 时,编辑器通用面板与有效配置预览实时刷新。
- [x] 三 app(Codex/Claude/Gemini)均应用通用面板数据源正本清源。
- [x] 前端测试覆盖:通用面板读 profile、default 只读、自建可编辑、预览实时刷新。
- [x] 用户可见文案(只读提示等)同步维护中文、英文、日文。

## Blocked by

- `041-codex-top-level-route-backfill.md`