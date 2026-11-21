# 007-mcp-row-ops-and-ui-polish-anchor.md

Status: anchor

## Problem

K Switch 用户在日常四个触点遇到摩擦：模型选择弹窗搜索框与列表左右错位且无关闭通道；供应商全屏表单（含 pi）只能点左上角返回；pi 模型测试被全局互斥锁限制一次一个；MCP 管理页同一逻辑服务器被格式噪音拆成两行、行内应用图标启停大面积静默失效（只能进编辑表单改）、官方示例配置粘贴即报错。本批次消除这组交互摩擦，并把 MCP 行操作校正到 ADR-0005/0013 的磁盘真相语义。

## Decisions

- MCP 聚合语义、行操作身份（应用 + 磁盘条目名）、惰性建档回收站 → `.docs/adr/0013-mcp-semantic-aggregation-and-disk-row-ops.md`（含被拒的名称强制合并等选项）。CONTEXT.md「磁盘发现项」已同步精化：内容一致指规范化语义一致，非字节一致。
- 右上角关闭按钮只进四处：供应商添加、供应商编辑、pi 供应商表单（FullScreenPanel 可选参数开启）、模型选择弹窗（共享组件内置 X）；其余全屏面板不动。X 与左上角返回共用同一 onClose 通道，脏状态放弃确认照常生效。
- pi 并发模型测试复刻 Codex 侧 `useStreamCheck` 的 `checkingIds: Set` 模式，每行独立 spinner 与 toast；不加「测试全部模型」按钮。后端测试通道不动（073 已复用 Codex 流式路径）。
- MCP 预设裁为 自定义 / fetch / context7 / server-sequential-thinking；移除 time、memory；预设 id `sequential-thinking` 更名为 `server-sequential-thinking`（对齐 npm 包名，兼作新增条目默认 id 与面板徽章匹配键）。
- 粘贴导入接受 `mcpServers` 包装、command 整行字符串、url-only 远程形态；多服务器粘贴弹确认后全部导入并按表单勾选应用启用；Windows 裸 `npx` 不自动改写为 `cmd /c`，所见即所得（tavily 场景可改用纯 URL 远程形态绕开）。

## Out of scope

- 其余 FullScreenPanel 使用方（MCP 表单、端点测速、通用配置档案、Skills 仓库等）不加 X。
- 多服务器粘贴不拆分进单服务器表单编辑流。
- Windows npx 自动包装、官方示例占位 key 的智能替换。
- MCP 描述/标签等展示元数据的按名借用规则不变（仅作展示，不作操作身份）。
- pi 供应商卡片、列表等其他区域不改。

## Testing strategy

- 后端 Rust 夹具测试：临时目录放 Claude JSON / Codex TOML 的同一逻辑服务器 → 规范化后同哈希聚一行；env 不同 → 两行。磁盘直行 toggle 的写入、移除、惰性建档与失败不串写。
- 前端 vitest：`parseSmartMcpJson` 形态矩阵（mcpServers 单/多、单键包装、裸 spec、command 整行、url-only）；`mergeDiscoveredMcp` 以变体为操作身份；`PiModelsEditor` 并发测试态；弹窗与面板的布局类 / 关闭按钮存在性。
- 好测试 = 不联网、不依赖真实 harness 配置，断言行为与身份而非快照。
