# 048-common-config-profile-kind-split.md

Status: review

## Parent

用户现场反馈（2026-08-31 截图 p1/p2/p3）：retry 键写全局无效、凭据警告弹窗多余、管理档案与供应商面板不同步。经 grill-with-docs 三轮收敛决策。

## What to build

1. **分化通用配置为「全局通用」/「服务商通用」**（仅 Codex）：
   - `common_config_profiles` 加 `kind` 列（global/provider），providers 加 `provider_common_config_profile_id` 列（第二槽位）。
   - 服务商档案只排身份字段（base_url/env_key/wire_api/requires_openai_auth/experimental_bearer_token/name/model_provider/model_providers 硬拒），其余任意键允许。
   - 服务商档案在切换/保存时合并进激活 `[model_providers.<active>]`，档案值覆盖同名键。
   - 服务商 default 内容=激活路由表非身份键实时视图；保存=写回激活路由表。
   - 新建档案顶部加「全局|服务商」类型选择；列表按类型分组。
2. **彻底移除凭据警告弹窗**：删除 `looks_like_credential` 与 warnings 分支；前端移除确认弹窗与 `riskWarningTitle`/`riskWarningMessage` i18n 键。
3. **修复同步**：管理档案保存后 invalidate live 查询；default 在供应商面板可编辑保存（写磁盘）。

## Acceptance criteria

- [x] DB 迁移 v12→v13：kind 列默认 'global'，provider_common_config_profile_id 为 NULL，codex-provider-default 种子插入。
- [x] 服务商档案 CRUD：创建（种子=激活路由表非身份键）、保存（default→写回激活路由表；自建→仅 DB）、删除（不回滚已合并键）。
- [x] 服务商档案校验：身份字段硬拒+可行动文案；非身份键放行。
- [x] 合并优先级：服务商档案键覆盖路由表同名键。
- [x] 管理档案弹窗：新建档案顶部 全局|服务商 选项（仅 Codex）；列表按类型分组。
- [x] 供应商面板：default 可编辑保存（写磁盘）；管理档案保存后面板同步（invalidate live 查询）。
- [x] 凭据警告弹窗彻底移除（前端弹窗+后端 warnings 分支+looks_like_credential+i18n 键）。
- [x] 门禁：cargo fmt/clippy/test 全绿；前端 tsc/prettier/vitest 全绿。

## Implementation notes

- DB：`common_config_profiles` 重建表（UNIQUE 约束从 (app_type,name) 扩展到 (app_type,kind,name)）；`providers` 加 `provider_common_config_profile_id` 列。
- 后端：`layered_config.rs` 新增 `read_live_provider_common_config`/`save_live_provider_common_config`/`is_codex_provider_identity_field`；`common_config_templates.rs` 支持 kind 分流；`services/provider/live.rs` 的 `build_effective_settings_with_common_config` 末尾合并服务商档案进 `[model_providers.<active>]`。
- 前端：`CommonConfigProfiles.tsx` 加类型选择+分组列表+invalidate live 查询；`ProviderForm.tsx` default 可编辑（`commonReadOnly={false}`）+ 保存写回 default；`JsonEditor.tsx` 加 `isExternalUpdate` 标记防止外部值同步触发 onChange。
- i18n：新增 `kindGlobal`/`kindProvider` 三语；删除 `riskWarningTitle`/`riskWarningMessage`/`saveAnyway`（commonConfigProfiles 节）。

## Blocked by

None

## 验收备注

- **后续修复（2026-09-02，热修）**：048 初版构建在旧库（v12）上启动崩溃（`table common_config_profiles has no column named kind`）。根因：`create_tables_on_conn` 在迁移前运行种子，种子 INSERT 带 `kind` 列而旧表没有；`migrate_v12_to_v13` 重建表的 SELECT 也引用了旧表不存在的 `kind` 列。修复：种子按 `has_column(kind)` 分支插入；迁移 SELECT 在无 `kind` 列时用字面量 `'global'`；新增回归测试 `startup_on_a_genuine_v12_database_succeeds`（真实 v12 表形态 + 真实启动顺序）。用户数据无损：失败发生在原子 INSERT，迁移从未执行，修复后首次启动自动完成迁移（含迁移前备份）。
- 构建/测试环境变量：先 `export TMP="C:/Users/ASUS/AppData/Local/Temp" TEMP=$TMP USERPROFILE="C:/Users/ASUS"`。
- 本机 5 个 symlink 套件（disk_deletion/global_prompts/skill_discovery/skill_retarget/skill_sync）受安全软件拦截 symlink 遍历而失败（OS 错误 44），与本 issue 无关。
- GUI 人工验收点：新建服务商档案（种子=激活路由表非身份键）；保存服务商 default 写回激活路由表；管理档案保存后供应商面板同步；default 在供应商面板可编辑保存；含 MCP env token 的通用配置保存不再弹确认框。
