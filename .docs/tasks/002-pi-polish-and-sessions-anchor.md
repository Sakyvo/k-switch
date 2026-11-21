# 002-pi-polish-and-sessions-anchor.md

Status: anchor

## Problem

一批次 066–070 落地后的人工验收暴露了 pi 侧的观感与功能缺口：pi 页切入无淡入动画；卡片头像与主卡不一致（圆形/单字母）；「打开终端」按钮要移除（上次决策翻转）；「N 个模型」要挪到名称右侧。表单硬伤：供应商「编辑」点开整窗假死（未提示未响应，无法正常互动），模型测试全部报 OpenCode 缺 options.baseURL（后端正因一个 routing 错误）。升迁项：移植上游 3.20.x 的 pi 模型行内编辑（行内 ID+显示名、展开编辑、思考档位逐段映射照搬）与 pi 会话管理（浏览/详情/删除/复制恢复命令）；全部 harness 表单统一放弃「官网链接」字段，主页链接改为 baseUrl 派生剥 /v1（Claude 无 /v1 不动）;Skills 管理入口全 harness 暂时屏蔽（读盘流后续重写）。

## Decisions

1. **pi 卡片视觉（072)**：恢复与主卡一致的淡入切换动画；头像与 Codex 卡同一构件（圆角矩形）,`initials` 规则为「按空格分词取首字母（最多 2），单词名取前 2 字符」；拆 pi 卡 Terminal 按钮与上批刚刚引入的后端 `open_pi_terminal` 通道（决策翻转，不自留）;「N 个模型」槽移到供应商名称右侧。
2. **假死修复（071)**:bug 处理，红线规则不做范围拓展；根因未证实前首道手段是 jsdom 级别复现测试（PiPage 点编辑→ 表单可交互）,jsdom 复现不出来就按当前猜想简化路径（如 JsonEditor/dnd 设低）并把它作为 review 项转人工。
3. **pi 模型测试（073)**:`pi_check_model` 后端薄包装维护不变，但把 `AppType::OpenCode` 改为 `AppType::Codex`，瞬时 Provider 的 `settings_config` 用 codex 适配器认得的字段（`base_url` 蛇形 + `apiKey` 驼峰），其余流式逻辑零改动。
4. **pi 模型区域上游化（074)**：`PiModelsEditor` 重写为上游样式——每行模型 ID + 显示名直接可改，行展开后编辑「支持扩展思考/支持图片输入/上下文长度/最大输出 Token」；「思考档位」逐档映射编辑器照搬上游 3.20.3（七档 off/minimal/low/medium/high/xhigh/max，逐档自定义映射值，未覆写显示 "Pi 默认"）；「获取模型列表」+「添加模型」整合行进、废弃 `ModelEditDialog`(JSON 双格弹窗）与 `AddModelsDialog`（拉取多选）;Pi 模型初值语义（fallback/否决名单）不变。补三语缺失 `pi.model.*` 键（当前版本 UI 已漏裸 key)。
5. **pi 会话管理（075)**：新增 `session_manager/providers/pi.rs`(pi 自己的 jsonl 形态直读，母配置不动；读文件系统语义不动 ADR 0008 的读盘原则）;`SessionManagerPage` 对 pi 完整可用：列表 → 详情 → 消息流查看、删除二次确认（磁盘物理删）、恢复命令复制 chip(`pi --session '<full-path>'`);placeholder 去掉。省范围：不做搜索/工作区标签等加强。
6. **表单字段与派生链接（076)**：所有 harness 表单删「官网链接」输入；依次顺序改为「供应商名称/备注 → API 请求地址 → API Key」；主页/列表链接显示与点击统一走「websiteUrl 有则用其原文（兼容存量），无则由 baseUrl 剥尾 `/v1` 派生；Claude 一律原样」。
7. **Skills 屏蔽（077)**：所有应用的工具栏 Skills 按钮与 `/skills`、`/skills-discovery` 视图入口隐藏（前端渲染层面直接不渲染）；不动数据与同步命令；tray/设置不受影响。
8. PRD 2026-09-07 的 Out of Scope 同步：会话浏览移除，加入本批范围；提示词编辑仍然保留 out-of-scope 原状。

## Out of scope

- 上游 pi presets/catalog/binding(model capability 目录）、模型能力推断不引入；pi 母配置写路径仍然只来自表单保存。
- pi MCP/prompts 真实支持（piprompts 仍占位）。
- 思考档位的 profiles 目录不搬，只搬 UI 表单编辑器及其单模型落盘字段。
- 除官网链接外的表单语义都不动；恢复命令不做自动化运行（仅复制）。
- upstream 会话浏览的 sessions 终端恢复/筛选/按项目聚合视觉细节，不做比拼。

## Testing strategy

- **071**：先写 jsdom 复现卡（点击编辑按钮 → 表单输入仍可获得焦点/可键入）；若 jsdom 无复现，按剑landscape 法逐步排除（检查 dnd/JsonEditor/Portal 等 JS 铸剑）与人工手测记条目；guards：现有 pi 页测试不衰减。
- **072**：组件测试断言——无 circle 高度特征（无 `rounded-full`)、两行字段顺序、无终端图标、模型数随名称一行；AppSwitcher 切换动画断言（pi 用 motion 容器）；c 扩 i18n 键完整（三只语言文件里 `pi.model.*` 全在）。
- **073**：Rust 新单测：给 `pi_check_model` 的瞬时 provider 应按 codex 路径 hook（`AppType::Codex` + `base_url` + `apiKey` 存在于 settings_config)；现有 stream_check 的 hook 级断言不受影响（无网络真调，使用内部 mock 链）。
- **074**:vitest 组件测试：行内展开能编辑 4 个结构化字段；思考档位段写回 thinkingLevelMap；新加模型按初值（maxTokens 65536 / 图像否决名单）进来；废弃子文件不再被引用（tsc 校验）。
- **075**：后端 `providers/pi.rs`：在临时目录搭 fixture 断言扫描/删除/消息解析 + 不创建/不改目录，对畸形文件处理存活；前端 `SessionManagerPage` pi 分支：浏览/删除/复制命令 chip;placeholder 视图测试移除。
- **076**：表单组装快照断言字段序与官网链接缺席；卡片链接纯函数剥 `/v1` 结果断言（含 Claude 不剥；无 /v1 不动）。存量 websiteUrl 仍被读取。
- **077**：工具栏渲染断言（pi 与其他 app 均无 Skills 按钮）；GhostKeep 查询路径不在前端モック层出错。
- 全批门户：`npx tsc --noEmit` + `npx prettier --check` + `npx vitest run` 全绿；`cargo fmt --check` + `cargo clippy -D warnings` + `cargo test`（已知符号链接五红为基线外窗口，详见批次 001 汇总，本批不予修饰）。构建刷新走既有 `tauri build --bundles nsis` + delivery.ps1 链。
