# 047-codex-common-profile-sync-and-retry-key-reclassification.md

Status: review

## Parent

用户现场反馈（2026-08-29 截图）：「管理档案」与「编辑供应商」的通用配置不同步，且从「管理档案」保存含 `request_max_retries` 的 default 档案被 toast 硬拒（`Common-config profile contains a forbidden field: request_max_retries`）。修复方案经 plan-mode 与用户逐项确认（决策：三键归通用层；硬拒保留但文案指明去向）。

## What to build

修复 Codex 通用配置档案「不同步 + 无法保存」：

1. **改分类**：`request_max_retries`/`stream_max_retries`/`stream_idle_timeout_ms` 三键从路由层改归通用层——上游 Codex 对顶层这三键静默忽略（serde 未开 deny_unknown_fields），顶层出现是无害惰值而非功能损坏；社区模板与用户习惯把它们放在顶层作「全局默认」。`base_url`/`wire_api`/`env_key`/`name`/`experimental_bearer_token`/`requires_openai_auth` 保持路由硬拒（顶层出现等于功能损坏）。此项为对 041 的预期内部分回退，仅限这三键。
2. **硬拒文案可行动化**：报错指明字段归属与正确去处（Codex：`[model_providers.<id>]`；Claude/Gemini：服务商 env 端点面板），硬拒语义不变，不新增 locale 键。
3. **两面板严格同步**：`get_common_config_profiles` 命令改走 `list_profiles_with_live_default`，「管理档案」default 与「编辑供应商」通用面板同源（磁盘实时渲染）；default 档案保存改走 `save_live_common_config` 直接落盘（内容层唯一真相），不再更新会被渲染层遮蔽的 DB 快照；default 名称保持不可改。

## Acceptance criteria

- [x] 顶层含三键的 Codex 通用配置通过校验并可保存；保存后磁盘 config.toml 原样保留这些键且顺序不乱，读回渲染一致。
- [x] `base_url` 类路由字段仍被硬拒，报错文案指明归属面板。
- [x] 「管理档案」default 内容与「编辑供应商」通用面板严格一致（同一 live 渲染源）。
- [x] default 档案保存直接写磁盘；再次读取内容=live 渲染。
- [x] default 档案名称不可重命名（服务层守卫）。
- [x] 分类/回填测试更新：三键判通用且归位回填不再挪动；base_url 类照旧归位/判路由。
- [x] 新增回归测试：`common_config_validation.rs`（三键合法 + 路由违例仍硬拒）、`provider_service.rs`（default 保存三键落盘保序 + base_url 拒绝的可行动文案），全绿。
- [x] 门禁：`cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、受影响套件（common_config_validation/common_config_templates/layered_config/layered_config_claude_gemini/effective_files/provider_service=67）全绿。

## Implementation notes

- A：`layered_config.rs::routing_paths(Codex)` 与 `codex_config.rs::CODEX_TOP_LEVEL_ROUTE_FIELDS` 移除三键（后者附 047 注释说明）；`split`/`compose`/预览着色语义随动（三键现为通用/绿色）。
- B：`services/provider/common_config.rs::reject_blocking_issues` 改为中文可行动报错。
- C：`commands/provider.rs::get_common_config_profiles` 改调 `common_config_templates::list_profiles_with_live_default`；`services/provider/mod.rs::save_common_config_profile` 新增 is_default 分支：`parse_config_text`（已改为经 `split_config_text` 保序解析）→ `save_live_common_config` → 返回 `default_profile_live_view`；名称变更守卫（default 档案名称固定，不可重命名）。
- 不做：Claude/Gemini 分层分类；141 的 base_url 类归位逻辑；DB 既有 default 快照的物理清理（特性语义变更后不再被读取，无运行时影响）。

## Blocked by

None

## 验收备注（环境）

- 构建/货架机要求会话内 `export TMP/TEMP/USERPROFILE` 为真实绝对路径（`C:/Users/ASUS/...`），否则 link.exe 临时路径会落出字面 `%USERPROFILE%`（LNK1104），且个别 lib 测试会拿到坏 temp 目录。
- 验收时若运行全量集成测试：本机 5 个 symlink 相关套件（disk_deletion / global_prompts / skill_discovery / skill_retarget / skill_sync）当前受安全软件（Kaspersky avp / AlibabaProtect 类过滤驱动）拦截 symlink 遍历而失败（OS 错误 44，PowerShell 读取 mklink 链接文件被拒、MSYS cat 可读）——与本 issue 改动路径无关，属环境级问题，详见 2026-08-29 验收包说明。
- GUI 人工验收点：两面板 default 严格一致；保存含三键的 default 不再报错且磁盘顺序不乱；base_url 保存仍被拒且文案指明去向。
