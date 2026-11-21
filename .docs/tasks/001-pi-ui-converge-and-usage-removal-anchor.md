# 001-pi-ui-converge-and-usage-removal-anchor.md

Status: anchor

## Problem

K Switch 的 pi 页与工具栏在功能外的「观感与可达性」上仍落后于其余应用：pi 模式隐藏了全部工具按钮、`+` 按钮无效；pi 卡片视觉与主卡语法（头像、信息槽、hover 操作）不一致；设置页「主页面显示」顺序里 pi 因 APP_CONFIG 重复注册出现空 chip 且排序未定稿；BYOK 用量查询（ADR 0010 决议删除）的 UI/hook/命令仍在线；pi 模型初值需要按最新验收口径修订（maxTokens、读图否认名单）。上游 3.20.3 的 pi 实现经两轮截图比对已确认其 DB/additive 语义不回移（ADR 0008 复核记录），只做界面参考。

## Decisions

1. **A / 设置页顺序**（任务 066）：「主页面显示」顺序定稿为 Claude Code → Codex → pi → OpenCode → Hermes → OpenClaw → Gemini → Claude Desktop；删除 APP_CONFIG 中重复的 pi 注册项（空 chip 根因）；`ALL_APPS` 顺序与 App 默认激活 fallback 同步一致。
2. **B / pi 卡片重写**（任务 067）：拖拽把手 + 圆形首字母缩写头像 + 名称上/蓝色 baseUrl 下 + 右侧「N 个模型」信息槽（内置继承条目不显示）；去掉阴影与 backdrop-blur，视觉对齐主 ProviderCard（圆角边框 + hover 细描边）；副标题不再显示 api 字段；操作按钮 hover 才出现、右对齐：编辑/复制/删除；PiPage 增加 onDuplicate——打开表单预填副本，键名后缀 ` copy`（冲突时 `-2`、`-3` 去重）。两处点击：baseUrl 文本点击在浏览器打开派生链接（剥掉末尾 `/v1`，纯派生不存储、不加表单字段——用户拍板）；卡片链接/仪表图标点击 = 打开终端运行 pi（不做打开文件夹；后端经现有 open_provider_terminal 通道补一条不扩 AppType 枚举的薄命令路径）。
3. **C / pi 模式工具栏**（任务 068）：Skills/Sessions/MCP/Prompts/`+` 在 pi 模式不再隐藏；`+` 打开 pi 自有 PiProviderFormPanel（openAdd 状态从 PiPage 提升到工具栏），并移除 pi 页底部「添加供应商」按钮；Skills/MCP 复用全局面板（pi 作为初始选中项兼容处理）；Sessions/Prompts 显示「pi 暂不支持」占位，不接后端——上游 3.20.3 对二者的真实支持不回移，PRD Out of Scope 不变。
4. **D / 用量查询全局移除**（任务 069）：删除 BYOK 用量查询全部前端 UI/hook/表单入口与 Rust 侧 usage_script 服务、testUsageScript 命令、托盘配额显示；保留 deeplink `usageScript` 参数的解析兼容（忽略执行）与存量 `meta.usage_script` 字段（不迁移、不删除）。依据 `.docs/adr/0010-remove-byok-usage-query.md`。与上一批 064/065 的 token 用量统计移除（ADR 0009）是不同功能，互不覆盖。
5. **E / pi 模型初值修订**（任务 070）：`maxTokens` 131072 → 65536；`input` 默认含 image，命中读图否认名单（`deepseek-v4-flash`、`glm-5.2`、`glm-5.3`、`minimax-m2.7`、`minimax-m3`，按模型 ID 大小写不敏感精确匹配）的新增模型默认不含 image；`contextWindow` 维持 1048576 无模型级例外；`reasoning` + 五档恒等 thinkingLevelMap、`cost`/`compat` 不臆造均不变。名单集中在一个常量；拉取预选与手动添加共用同一初值构造点；仅影响新增模型，存量不动。CONTEXT.md 与 PRD 已同步修订。
6. **与上一批次（000 锚）的关系**：067 收口 062 未竟的 pi 卡片对齐（062 已 review，完成后以 067 视觉为准）；060 已调切换器顺序，066 在此基础上补设置页顺序与空 chip 修复，不重复排切换器。

## Out of scope

- 上游 pi 的 DB 存储、启用开关/additive 语义、isInConfig 蓝边高亮、会话浏览、提示词编辑、统一模型能力目录（ADR 0008 复核、PRD Out of Scope 不变）。
- pi 表单新增「备注」「官网链接」字段（链接为纯派生，无存储位）。
- 067 的「打开目录」行为（明确不做）与「在终端带参数选用供应商」（pi 侧 CLI 语义不在本批）。
- D 中对 deeplink usageScript 的报错提示文案重构（仅静默忽略）。
- E 对存量已保存模型的任何回填或迁移、对 058 排序/编辑语义的改动。
- A 中各应用默认可见性的再设计（仅排序与去重）。

## Testing strategy

- **066**：vitest 断言设置页可见性列表渲染顺序、无重复 pi、无空 chip；`ALL_APPS` 顺序单测；默认激活 fallback 用例。
- **067**：vitest 组件断言——无 `shadow-md`/`backdrop-blur` 类；首字母头像渲染；模型数槽位文案与内置继承条目隐藏；hover 操作按钮的可见性类；onDuplicate 预填副本（key 后缀与去重）；baseUrl 点击打开剥 `/v1` 链接；图标点击触发终端命令（mock `invoke` 断言新命令名与 cwd 语义）。Rust 薄命令单测（命令拼装，不真开终端）。
- **068**：vitest 断言 pi 模式下五个工具按钮渲染、`+` 打开 pi 表单、页底按钮消失、Sessions/Prompts 占位文案。
- **069**：`tsc --noEmit` 证明无 usage query 引用残留（grep 出口清单为空）；cargo 侧 commands/服务删除后 `cargo fmt --check`、`clippy -- -D warnings`、`cargo test` 全绿；deeplink 解析测试断言 usageScript 被忽略不报错；托盘菜单不再含配额项。
- **070**：vitest + Rust 文档层测试——初值构造对任意新模型给 maxTokens 65536、名单内五 ID（大小写变体）默认无 image、名单外默认含 image；拉取预选与手动添加走同一 builder；既有磁盘文件读取不回改。
- 全批次构建级 gate：`pnpm typecheck && pnpm format:check && pnpm test:unit` + `cargo fmt --check && cargo clippy -- -D warnings && cargo test`（均落 `.target/`）。
