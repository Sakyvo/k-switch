# 010-window-settings-pi-contract-anchor.md

Status: anchor

## Problem

K Switch 的窗口纵向空间不足，设置页包含过时或重复的说明与开关，pi 供应商表单和默认模型管理仍有若干不一致；同时 `models.json` 的人工可维护格式需要成为明确的持久化契约。

## Decisions

- 默认窗口主要增加纵向空间；左上角 K Switch 品牌区域与齿轮均进入设置。
- 通用设置新增全局“动画”开关，默认启用；只控制页面切换及进入/退出过渡，不影响 hover 等局部交互。开启时现有播放速度加快约 1.5 倍，关闭时即时显示。
- pi 卡片仅在展示层去除 URL 尾部 `/v1`；保存、请求与磁盘配置不变。pi 请求头按钮改为同一标题行右侧的“添加”。pi 管理与测速复用 Claude/Codex 通道，当前 baseUrl 为第一候选并与其他候选去重。
- Claude/Codex/pi 供应商名称字段整行；pi 删除顶部图标并将标识改为供应商名称；Claude/Codex 删除备注字段全链。设置中的 Claude Code 插件、初次安装确认、首选终端入口连代码拔除；新供应商通用配置设置入口删除，但新增供应商始终强制关联 default 档案。
- 主页面显示恢复整体 chip 拖拽；拖拽期间锁定页面滚动，防止靠近上下边缘时窗口滚动。设置语言/主题/主页面显示灰色说明删除。
- 高级页顺序固定为模型测试配置、配置文件目录、数据管理、备份与恢复、云同步、日志管理；目录页仅列出本地存在目录，每行 folder 打开与 copy 复制，删除浏览/恢复默认及其他编辑操作。默认测试模型分别为 `claude-opus-5.5`、`gpt-6-astra@low`、`gemini-3.8-flash-preview`。
- 关于页删除本地路径/环境诊断，新增只读 pi 模型默认填入表，唯一读取 `src-tauri/pi-model-profiles.md` 的特别处理模型。
- qwen3.8 系列画像 contextWindow 为 262144，通用未命中兜底仍为 1M。
- `models.json` 规范化保存键序：供应商为 `baseUrl → apiKey → api → compat → models`，模型为 `id → name → input → reasoning → thinkingLevelMap → contextWindow → maxTokens`。未知供应商字段置于 compat 与 models 之间，未知模型字段置于 maxTokens 之后；缺失字段不补写，所有值/数组顺序/未知字段保留。

## Out of scope

- hover 动画与按钮局部状态动画不受全局动画开关影响。
- pi `/v1` 只做展示格式化，不改变保存和请求。
- 通用配置档案底层能力、其他供应商表单和 qwen3.8 以外画像不扩展。
- 不删除 models.json 未列出的未来字段。

## Testing strategy

- 前端 vitest：设置开关/顺序/文案与移除项，动画开关对页面 transition 的即时/加速状态，整体拖拽滚动锁，pi 表单和端点候选，供应商名称整行，备注/终端/旧开关不再出现。
- Rust：models.json 供应商和模型键序规范化、未知字段与缺失字段保留，qwen3.8 contextWindow 画像；设置旧键忽略且新供应商强制 default 档案。
- 全量门禁：tsc、prettier、vitest、cargo fmt/clippy/test；完成后按 AGENTS.md 重建并刷新安装包交付目录。
