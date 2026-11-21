# K Switch ｜ 人工验收包（047–049：2026-09-05；050–053：2026-09-08；054–059：2026-09-10；060–065：2026-09-13）

初始批次交付：2026-08-29 ｜ 047 修复后重交付：2026-08-31 ｜ 048 分化后重交付：2026-09-01 ｜ 048 启动热修重交付：2026-09-02 ｜ 049 修正后重交付：2026-09-04 ｜ 049 弹窗切换修复重交付：2026-09-05 ｜ 构建入口：`CARGO_BUILD_JOBS=1 npx tauri build --ignore-version-mismatches --bundles nsis`

## 一、交付物（版本与指纹）

| 项 | 值 |
| --- | --- |
| 版本 | 1.0.0（051 起全身份 K Switch） |
| 可执行文件 | `.target/app/k-switch.exe`（29,819,392 B，SHA-256 `e1f516881cd10185a9769c7b1ce72c61008aa08b464b0fd591a05cfa04f80229`） |
| 安装包 | `.target/installer/K Switch_1.0.0_x64-setup.exe`（9,740,068 B，SHA-256 `034dd1ec2227ea1f757e86d2a0b039bb5b7fb53ca4a82b5dfa88bcd3443d6bc1`） |
| 来源指纹 | 见 `.target/delivery.json`（`scripts/fingerprint.py` 实时计算；055–059 列车交付后随构建刷新） |
| 交付状态 | `pending-manual-acceptance`（`delivery.json` 已更新；`.target/app-prev/` 守卫不变） |
| 聚合快捷方式 | `K:\Projects	argets\k-switch.lnk` → `.target/app/`（旧 `cc-switch-lite.lnk` 已删除） |
| 聚合快捷方式 | `K:\Projects\targets\cc-switch-lite.lnk` → `.target/app/`（指向不变，无改动） |

启动方式：直接运行 `.target/app/cc-switch-lite.exe`，或用安装包安装后从开始菜单启动。Lite 与官方 CC Switch 可共存（应用身份与私有数据隔离，仅共享 Harness 实际配置）。

## 二、本批次内容

### UI 对齐与统计移除批次 060–065（Status: review，2026-09-13）
- **060 切换器**：pi 移到 Codex 后、Gemini 前（ALL_APPS 与可见性设置同源调整）；按钮 px-3 对齐上游 3.20.3。
- **061 主页卡片**：逐字对比上游后判定布局规格已同源，仅记录判定（Grok/OpenClaw 默认模型等上游新功能按本地优先不回移）。
- **062 pi 列表卡片**：统一为主页卡片同族样式（rounded-2xl 规范），编辑/删除改图标按钮，模型元数据徽章从列表卡移除。
- **063 pi 供应商子页面**：表单从窄对话框改为 FullScreenPanel 全屏子页（与 Codex 供应商同款），模型管理并入右栏；上下文窗口（1M/256k 人读格式）、输入类型、reasoning 等元数据在子页模型行显示。
- **064 统计 UI 移除**：设置页「使用统计」tab（6→5）、顶栏统计入口按钮、UsageDashboard 组件树、proxy 面板「启用日志记录」开关全部删除；118 个专属 i18n 键清理；BYOK 额度/查询脚本保留。
- **065 统计后端拆除 + v14 迁移**：usage_stats/session_usage*/proxy::usage 管线全删；v14 迁移 DROP proxy_request_logs / model_pricing / usage_daily_rollups / session_log_sync 四张表（升级前自动备份）；决策依据见 `.docs/adr/0009-remove-token-usage-statistics.md`。

### pi 接入批次 054–059（Status: review，2026-09-10）
- **054 母配置文档层**：`~/.pi/agent/models.json` 唯一事实源；保序读写、未知字段透传、三态分类（缺失/合法/损坏+定位）、供应商与模型全操作、Pi 模型初值（1M 上下文/图片输入/reasoning true/五档恒等映射）；绝不读写 `auth.json`/`settings.json`（11 个单测）。
- **055 pi 页骨架**：第 8 个应用入口（官方 π logo）；只读列表按文件键序；文件监听 + 磁盘取代（外部修改实时刷新并提示）；缺失→空态；损坏→修复模式（原始文本编辑器+错误定位）。
- **056 拖拽排序**：列表拖拽手柄 + 「保存顺序」条；保存才落盘；外部修改使暂存顺序作废。
- **057 供应商表单**：添加（无预设、追加末尾）/编辑/重命名（保位 + defaultProvider 只读警告）/删除（二次确认物理移除）；结构化字段 + JSON 兜底；内置继承型徽章。
- **058 模型管理**：拉取（OpenAI 系 Bearer + Anthropic 系 x-api-key 双协议；google 系明确提示）+ 字母序预选 + 手动输入；新增模型自动套 Pi 模型初值；模型行编辑/删除/拖拽排序随「保存供应商」落盘。
- **059 表单内模型测试**：所选模型旁 Play 按钮；以表单暂存内容构造瞬时供应商复用流式检查内核；`!command` 凭据按字面值测试并提示；结果不回显密钥。
- 边界：pi 无启用开关/无当前概念/不参与代理、故障转移、MCP、Skills、云同步、深链导入（ADR 0008）。

### 051 K Switch 构建与交付身份（Status: review，2026-09-08）
- Cargo 包与二进制更名 `k-switch` → `k-switch.exe`；Tauri `productName="K Switch"`、`identifier=com.kswitch.app`、深链 scheme `k-switch://`（`ccswitch-lite://` 不再注册）。
- Flatpak 三个清单更名为 `com.kswitch.app.*` 并同步内容；CI 产物名与产物路径（全面转到 `.target/cargo/...`）更名。
- 把 `.docs/build-output.md` 契约中三份缺失脚本补为实物：`scripts/delivery.ps1`（app/installer 原子刷新 + 指纹落账）、`scripts/verify.ps1`（9 项守门）、`scripts/shortcut.ps1`（聚合快捷方式）。交付现已脚本化。
- 前端身份常量模块（`src/config/liteIdentity.ts`）值全切：产品名、WebDAV 根、主题与全部 localStorage 键为 `k-switch` 前缀。
- **注意事项**：全量构建会一次性写 ~30MB 产物，机器空闲内存 <4GB 时可能 OOM（本批次已按 jobs=1 + 内存门槛规避）。

### 050 K Switch 身份常量 + 一次性数据目录搬迁（Status: review，2026-09-08）
- 后端身份常量层全量切换：`.k-switch` / `k-switch.db` / `k-switch://` / `k-switch-sync` / `k-switch-model-catalog.json` / 托盘 id / 日志名 / 主题键；保留端口 15731 与 Claude Desktop profile UUID（ADR 0007）。
- 一次性搬迁：启动时在日志/数据库建目录之前完成；旧目录独存→原地重命名；新目录为空壳→照常搬迁；新旧并存且新目录非空→弹窗让用户择一（选旧则新目录改名为 `.k-switch.replaced-backup-*`，不删除）；有自定义数据目录覆盖的用户完全不受影响。
- 顺手修复 048 批次遗留：空实例判定把 048 新增的 `codex-provider-default` 种子行误判为"非空"，导致 `instanceless_integration` 4 用例失败——已补白名单（该失败先于新批次存在，非 050 引入）。
- Codex 供应商表线格式 id `ccswitch` 保留不改（共享 Harness 配置兼容）。
- 已知中间状态：050 后托盘 tooltip 为 K Switch，窗口标题仍为 CC Switch Lite（tauri 配置更名属 051）。

### 045 有效配置保序与来源着色（Status: review）
- Codex TOML 读/写统一 `toml_edit` 保序引擎：读盘 → 编辑器 → 写盘不再错序；「管理档案」default 与「编辑供应商」通用配置面板字段顺序一致；保存后不再反复弹「磁盘配置已被外部修改」（读写字节一致）。
- 有效配置 config.toml 逐行按来源着色：路由蓝 / 通用绿 / 本地路由覆盖黄（provenance 点号路径映射 + 祖先回退）。
- 合成顺序与写入事务一致（routing → common 补缺 → overlay 覆盖）。
- 顺手修复既有回归：AddProviderDialog 非标签路径未接 `onDirtyChange`（036 引入），导致脏状态取消无守护——已补上并恢复测试通过。

### 046 Codex 有效配置去重 auth.json（Status: review）
- Codex 有效配置预览仅含 `config.toml` 一张卡，不再重复渲染 `auth.json`；`CodexAuthSection` 仍是唯一凭据编辑入口；Claude/Gemini 预览不变。

### 047 Codex 通用配置档案「不同步 + 无法保存」修复（Status: review，2026-08-29 用户现场上报，经 plan-mode 决策后实施）
- **改分类**：`request_max_retries`/`stream_max_retries`/`stream_idle_timeout_ms` 三键从路由层改归通用层（上游 Codex 对顶层三键静默忽略，属无害惰值；对 041 的预期内部分回退，041 文档已加注）。顶层保存不再被「forbidden field」硬拒。
- **硬拒文案可行动化**：`base_url` 类真路由键仍硬拒，报错改为中文并指明归属面板（Codex `[model_providers.<id>]` / Claude·Gemini env 端点）。
- **两面板严格同步**：「管理档案」default 与「编辑供应商」通用面板读同一 live 磁盘渲染源；default 档案保存直接落盘（`save_live_common_config`），不再写被遮蔽的 DB 快照；default 名称不可重命名（服务层守卫）。
- 新增并过 4 个回归测试（三键合法、路由违例硬拒文案、default 保存落盘保序、base_url 拒绝指引）。

### 048 通用配置档案分化为「全局通用」/「服务商通用」（Status: review，2026-08-31 用户现场上报，经 grill-with-docs 三轮收敛后实施）
- **DB 迁移 v12→v13**：`common_config_profiles` 加 `kind` 列（global/provider），重建表扩展 UNIQUE 约束为 `(app_type, kind, name)`；`providers` 加 `provider_common_config_profile_id` 列（第二槽位）；种子 `codex-provider-default`。
- **服务商通用档案**（仅 Codex）：只排身份字段（base_url/env_key/wire_api/requires_openai_auth/experimental_bearer_token/name/model_provider/model_providers 硬拒+可行动文案），其余任意键允许；切换/保存时合并进激活 `[model_providers.<active>]`，档案值覆盖同名键；服务商 default 内容=激活路由表非身份键实时视图，保存=写回激活路由表。
- **管理档案弹窗**：新建档案顶部加「全局|服务商」类型选择（仅 Codex）；列表按类型分组。
- **供应商面板**：新增「服务商配置档案」下拉（仅 Codex）；default 可编辑保存（写磁盘），管理档案保存后供应商面板同步（invalidate live 查询）。
- **凭据警告弹窗彻底移除**：删除 `looks_like_credential` 与 warnings 分支；前端移除确认弹窗与 `riskWarningTitle`/`riskWarningMessage`/`saveAnyway` i18n 键。
- **JsonEditor 修复**：加 `isExternalUpdate` 标记，防止外部值同步触发 onChange 误标 dirty。

### 049 档案管理 UI 修正包（Status: review，2026-09-04 实施，由 048 人工验收反馈驱动）
- **分割线去重**：供应商区块容器从 `border-y` 改为 `border-b`，与前一区块的下边线只保留一条。
- **弹窗类别同步**：管理档案弹窗不再按入口类型过滤加载——打开后两个类别都可查看；「全局/供应商」开关既是「新建种子类型」也是「正在查看的类别」，切换时若当前有未保存草稿会弹放弃确认框，确认后选中目标类别的 default（或第一条）。
- **移除「复制 default 为新档案」全链路**：按钮 / Tauri 命令 `copy_default_common_config_profile` / 前端 `copyDefaultCommonConfigProfile` API / 后端模板函数与配套测试 / msw handler 一并清除（零冗余）。
- **「服务商」→「供应商」更名**：`zh.json` 中全部 22 处 UI 文案统一改为「供应商」；前端源码的 `defaultValue` 与 layered 预览侧边标签同步更新；`CONTEXT.md` 中术语「服务商路由配置」「服务商通用配置」更名为「供应商路由配置」「供应商通用配置」并连带 avoid 列表。en/ja 无改动（本来就是 provider）。
- **「磁盘配置已被外部修改,已按磁盘版本刷新」toast 默认关闭**：`AppSettings` 新增设备级字段 `show_disk_config_toast`（默认 `false`）；设置页「常规」新增开关「磁盘配置变更弹窗」；三个分层编辑器（Codex / Gemini / Claude）的 `useLiveConfigWatch` 回调按此开关决定是否弹 toast（数据照刷，只是默认静默）。
- **相关修复**：`settings.AppSettings` 默认构造补 `show_disk_config_toast: false`（首次迁入库）；`CONTEXT.md` 术语改名后顺手把散文里的「服务商」统一为「供应商」。

### 049 弹窗切换修复（2026-09-05，用户验收反馈后热修）
- **真因**：`list_profiles_with_live_default_by_kind(kind=None)` 只算了一次**全局**实时视图，却把**所有** default（含供应商 kind）的内容都替换成全局文本——供应商 default 显示的是全局内容，所以点「供应商」标签看着「没切过去」。
- **修复**：改为对每个 default 按其自身 `kind` 取对应实时视图（全局 default→全局 live，供应商 default→激活路由表非身份键 live）。
- **空隙**：两档案区块外层 `space-y-6` + 各自 `py-4` 叠加导致区间距过大；改为 ProviderForm 中两实例包 `space-y-0`，供应商实例顶部紧邻、只保留底部边线收口与 `pt-2` 呼吸空隙。
- **测试**：后端新增 `listing_all_kinds_keeps_each_default_live_view_separate`（断言两种 default 内容互不串）；前端新增 `CommonConfigProfilesKindSwitch.test.tsx` 4 用例（全局入口/供应商入口各自初始内容正确 + 双向切换内容同步）。

### 048 热修：旧库（v12）启动崩溃修复（2026-09-02，用户现场上报「Database Initialization Failed: table common_config_profiles has no column named kind」）
- **根因**：`create_tables_on_conn` 在迁移前运行种子，048 初版的种子 INSERT 带 `kind` 列，旧库（v12）表无该列直接报错；`migrate_v12_to_v13` 重建表的 SELECT 也引用了旧表不存在的 `kind` 列（COALESCE 仍引用列名）。
- **修复**：种子改为 schema 感知（`has_column(kind)` 分支插入新旧两种列清单，均 `INSERT OR IGNORE` 幂等；服务商 default 种子在无 kind 列时跳过，由迁移补种）；迁移 SELECT 按 `has_column` 分支（真实 v12 用字面量 `'global'`，边界形态保留原 `kind` 值）。
- **回归测试**：新增 `startup_on_a_genuine_v12_database_succeeds`——手工建真实 v12 形态表（无 kind、旧 UNIQUE、旧索引），按真实启动顺序跑 `create_tables_on_conn` + `apply_schema_migrations_on_conn`，断言到 v13 且各 default 归属正确。
- 用户数据无损：失败发生在原子 INSERT，迁移从未执行；修复后首次启动会自动完成 v12→v13（含迁移前备份）。

## 三、后台质量门（2026-09-01 重验，全部通过）

| 门 | 命令 | 结果 |
| --- | --- | --- |
| Rust 格式 | `cargo fmt --check` | ✅ |
| Rust 静态检查 | `cargo clippy --features test-hooks -- -D warnings` | ✅ |
| Rust lib 测试 | `cargo test --features test-hooks --lib` | ✅ 1247/1247 |
| Rust 集成测试 | 047+048 相关套件 | ✅ provider_service 67 / common_config_validation 7 / common_config_templates 10 / layered_config 16 / layered_config_claude_gemini 10 / effective_files 5 |
| Rust 集成测试 | 其余非 symlink 套件 | ✅ 23 套件串行全绿（见「六」例外说明） |
| 前端类型 | `npx tsc --noEmit` | ✅ 0 错误 |
| 前端格式 | `npx prettier --check "src/**/*.{js,jsx,ts,tsx,css,json}"`（format:check 声明 glob） | ✅ |
| 前端测试 | `npx vitest run` | ✅ 81 文件 / 410 测试 |

已知非阻塞项：`cargo clippy --tests` 在 `instanceless_integration.rs` 有 3 处既有 bool 断言告警（先于本批次存在，不在声明的质量门范围内，未动）。

## 四、人工验收清单（GUI 验证步骤）

1. **048 热修启动（首要）**：用旧版（≤048 初版）数据目录 `%USERPROFILE%\.cc-switch-lite\` 启动本新构建，应**正常进入主界面**（自动完成 v12→v13 迁移），不再出现「Database Initialization Failed: table common_config_profiles has no column named kind」。启动后可在「管理档案」中看到 Codex 多出供应商类型的 default。
2. **048 分化**：编辑 Codex 供应商 → 通用配置档案下拉旁出现「供应商配置档案」下拉；管理档案弹窗新建档案顶部有「全局|供应商」选项；列表按类型分组。
3. **048 供应商档案**：新建供应商档案（种子=当前激活供应商路由表的非身份键，如 retry 三键）；保存供应商 default 写回激活路由表；自建供应商档案保存仅更新 DB（不写磁盘）。
4. **048 硬拒**：在供应商档案里写 `base_url = "..."` 保存，被拒且文案指明应放路由面板。
5. **048 合并**：切换/保存供应商后，磁盘 config.toml 的 `[model_providers.<active>]` 包含供应商档案的键（档案值覆盖同名键）。
6. **049 弹窗同步**：从全局「管理档案」进入默认显示全局列表；从供应商「管理档案」进入默认显示供应商列表；在弹窗顶部点击另一个类别，内容与列表同步切换（未保存草稿会弹放弃确认）。
7. **049 新建按钮**：左侧只剩「+ 新建档案」，不再有「复制 default 为新档案」。
8. **049 toast 开关**：在 Codex 编辑器打开期间用外部编辑器改 config.toml，不应弹出「磁盘配置已被外部修改,已按磁盘版本刷新」；到 设置 → 常规 打开「磁盘配置变更弹窗」后再改一次，应弹出。
9. **R2 移除**：保存含 `mcp_servers.context7.env.UPSTASH_REDIS_REST_TOKEN` 的通用配置，不再弹「有字段看起来像凭据」确认框，直接保存。
10. **R3 同步**：管理档案弹窗编辑 default 保存后，供应商面板的通用配置立即同步；供应商面板编辑 default 保存后，管理档案弹窗内容同步。
11. **047 同步**：「管理档案」弹窗的 default 内容与「编辑供应商 → 通用配置」面板逐字段一致；从「管理档案」保存含 `request_max_retries = 6` 等三键的 default 不再弹 forbidden-field toast，保存后磁盘 config.toml 保留这些键且字段顺序不乱。
12. **047 硬拒**：在通用档案里写顶层 `base_url = "..."` 保存，仍被拒，且 toast 文案指明该键应放到供应商路由面板（Codex `[model_providers.<id>]`）。
13. **045 保序**：编辑供应商 → 通用配置面板，与管理档案 default 对比字段顺序一致；反复保存不再出现「磁盘配置已被外部修改」提示循环（049 默认静默，需在设置中开启）。
14. **045 着色**：编辑供应商 → 有效配置 → config.toml 卡片，逐行背景色：路由行蓝、通用行绿（如有本地路由覆盖则黄）；047 后三键行为通用（绿）。
15. **046 去重**：Codex 有效配置只有 config.toml 一张卡，无 auth.json 卡；凭据仍在 CodexAuthSection 单独编辑。
16. **AddProviderDialog 守护**：新增供应商（OpenCode 等无标签页应用）修改内容后按取消/Esc/返回，应弹「放弃更改」守护而非直接关闭。
17. **回归抽查**：切换供应商（Claude/Codex/Gemini）后各 Harness 磁盘配置正常写入；Skills/MCP 磁盘发现、删除与分发入口可用。
18. **050 搬迁（仅旧目录）**：若 machine 上只有 `%USERPROFILE%\.cc-switch-lite`，启动本次构建后该目录应原样变为 `%USERPROFILE%\.k-switch`（内容不变），应用正常进入。
19. **050 搬迁（并存）**：人工在 `%USERPROFILE%` 下同时准备 `.cc-switch-lite`（含内容）与 `.k-switch`（含内容），启动应弹出选择框——选「是」后旧数据成为 `.k-switch`、原新目录改名为 `.k-switch.replaced-backup-*`；选「否」则两目录保持不动、应用走新目录。
20. **050 托盘**：系统托盘的 tooltip 已显示 K Switch；窗口标题自 051 起同为 K Switch。。

21. **051 全身份一致性**：`.target/app/k-switch.exe` 启动后窗口标题与关于页显示 K Switch；托盘 tooltip 为 K Switch；安装包文件名为 `K Switch_1.0.0_x64-setup.exe`；卸载后注册表/自启动项无 K Switch 残留。
22. **051 深链**：`k-switch://v1/import?resource=provider&app=claude&name=T` 链接唤起应用（如环境允许），日志显示按新 scheme 处理。
23. **055 pi 页**：应用切换器出现 pi（第 8 个 logo）；进入 pi 页显示 `~/.pi/agent/models.json` 的服务商（顺序与文件一致）；用外部编辑器改 models.json 保存后，pi 页数秒内自动刷新并出现琥珀色提示条。
24. **055 修复模式**：手工把 models.json 改坏（如删一个逗号），pi 页出现红色错误卡与「进入修复模式」；修复后保存，列表恢复。
25. **056 排序**：拖动服务商卡片手柄，出现「保存顺序」条；保存后用文本编辑器打开 models.json 验证键序已变；拖动后不保存直接外部改文件，暂存顺序应被磁盘版本取代。
26. **057 表单**：添加供应商（中文名）→ 保存 → models.json 末尾出现该键；重命名一个恰好是 pi 默认服务商的键 → 出现警告；删除供应商有二次确认。
27. **058 模型**：填 baseUrl+apiKey 后「拉取模型」→ 字母序预选框；勾选若干 + 手动输入一个 id → 确认后模型行出现且带 1M/图片/reasoning 初值；拖拽模型行排序后保存供应商，文件内数组序一致。
28. **059 测试**：模型行 Play 按钮对可用组合显示成功 toast（含延迟）；对不可用模型显示失败摘要；apiKey 填 `!echo x` 形态时按钮 title 出现「按字面值测试」提示。
29. **060 切换器**：应用切换器顺序为 Claude → Claude Desktop → Codex → pi → Gemini → OpenCode → OpenClaw → Hermes；设置页「主页面显示」顺序一致。
30. **062/063 pi 子页**：pi 列表卡片与主页卡片视觉一致（图标按钮）；点「编辑」进入全屏子页面（back 返回），模型行显示上下文（如 1M/256k）与输入类型；列表卡上无这些徽章。
31. **064 统计移除**：设置页仅 5 个 tab（无「使用统计」）；主页顶栏无统计图表按钮；代理面板无「启用日志记录」开关。
32. **065 数据删除**：在旧数据机器上升级启动后，`~/.k-switch/k-switch.db` 不再含 proxy_request_logs / model_pricing / usage_daily_rollups / session_log_sync 表（迁移前自动备份仍在 backups/）。

## 五、处于 review 的 issue（按 yako 工作流，后台验证完成、待人工 GUI 验收，不阻塞交付）

016 Skills 磁盘发现 ｜ 017 MCP 磁盘发现 ｜ 018 彻底删除 ｜ 019 显式分发 ｜ 020 共享 Skill 位置 ｜ 021 Codex 分层供应商配置 ｜ 022 Claude/Gemini 分层配置 ｜ 023 通用配置档案 ｜ 024 严格表单同步 ｜ 025 路径感知校验 ｜ 026 本地路由覆盖 ｜ 030 Codex 默认模型组合框 ｜ 032 模型测试配置草稿 ｜ 033 供应商表单注水与 base_url ｜ 045 有效配置保序与来源着色 ｜ 046 Codex 去重 auth.json ｜ 047 通用配置档案同步与三键重分类 ｜ 048 通用配置档案分化全局/供应商 ｜ 049 档案管理器 UI 修正包 ｜ 050 K Switch 身份常量与目录搬迁 ｜ 051 K Switch 构建与交付身份 ｜ 054–059 pi 接入批次 ｜ 060–065 UI 对齐与统计移除批次

其余 issue（001–015、027–029、031、034–044）均 done。

## 六、已知风险与本机环境说明

- **symlink 套件环境级失败（非代码问题）**：本机 5 个套件（`disk_deletion` / `global_prompts` / `skill_discovery` / `skill_retarget` / `skill_sync`）自 2026-08-30 下午起失败，根因是 Windows 错误 44「不受信任的装入点」——symlink 遍历被安全软件过滤驱动拦截。纯环境探针证据：同一 mklink 链接 MSYS `cat` 可读、PowerShell `Get-Content` 报错 44（按进程拦截特征）；Defender 已禁用、`fsutil symlinkEvaluation` 全开；上午同一批套件曾全绿，中途 `cargo clean` 删除约 30 GiB 后出现。机器进程清单含 Kaspersky(`avp`) 与 AlibabaProtect。**与 045/046/047/048 代码路径无关**（未触碰 skill/prompt/disk 模块）。换干净机器或调整安全软件后可用 `cargo test --features test-hooks --test disk_deletion --test global_prompts --test skill_discovery --test skill_retarget --test skill_sync` 复验。
- **构建/测试环境变量**：本机 bash 会话的 `TMP/TEMP` 可能是未展开的 `%USERPROFILE%` 字面量，会导致 link.exe 临时路径坏掉（LNK1104）且个别测试取到坏 temp 目录。任何 cargo/tauri 操作前先 `export TMP="C:/Users/ASUS/AppData/Local/Temp" TEMP=$TMP USERPROFILE="C:/Users/ASUS"`。
- **内存约束**：机器 15.9 GB RAM 常态只剩 2–4 GB 空闲；`cargo` 需 `CARGO_BUILD_JOBS=1` 串行，release 链接曾出现瞬态 `0xc0000142`，重试即过；全量 debug 测试并行跑可能触发页面文件不足（1455），分级串行跑即可。
- pnpm 通过 corepack shim（`K:/Cmdline/corepack-shims`）提供，`PNPM_CONFIG_VERIFY_DEPS_BEFORE_RUN=false` 用于绕过 pnpm 11 的依赖状态检查（仅会话级环境变量，未改仓库）。
- **symlink 套件已于 2026-09-08 恢复正常**（`skill_discovery` 9/9、`disk_deletion` 12/12），AV 拦截属瞬时现象；全量后端套件（CARGO_BUILD_JOBS=1）31 套件全绿。
- **pnpm 通道**：本会话使用 `~/AppData/Local/pnpm-shim`（corepack 内的 pnpm 9.15.9）；pnpm 11 的 verify-deps 会因 ignored-builds 中断 `tauri build`，不能裸用。
- **内存**：release 构建需空闲内存 ≥4GB（低于约 2GB 时 rustc OOM / STATUS_STACK_BUFFER_OVERRUN）。
- `.docs/build-output.md` 引用的 `scripts/delivery.ps1` / `verify.ps1` / `shortcut.ps1` 仓库中并不存在，本包按契约语义以内联 shell/Python 等效完成（哈希、来源指纹、app/app-prev 轮转、快捷方式核验）——如需固化脚本可作为后续 issue。
