# 097-mcp-semantic-aggregation-and-disk-row-ops.md

Status: done

## Parent

`007-mcp-row-ops-and-ui-polish-anchor.md`（决定见 `.docs/adr/0013-mcp-semantic-aggregation-and-disk-row-ops.md`）

## What to build

按 ADR-0013 重做 MCP 面板的行身份与行操作，修掉「同一 MCP 拆两行、图标启停静默失效、只能进编辑表单改」三连问题：

1. 语义规范化聚合：发现管线对每个应用读回的 server spec 先规范化为统一语义形态（传输类型归一解析、剥离 enabled/source 等 UI 辅助字段、键序与序列化结构无关化），聚合哈希以规范化结果计算。同一逻辑服务器在 Claude（JSON）与 Codex（TOML）间的格式噪音不再拆行；规范化后仍不同的同名项仍是独立变体、分别成行。
2. 行 toggle 直通磁盘：行内应用图标的启停以（应用, 磁盘条目名）定位操作目标——禁用即从该应用配置移除该条目，启用即把该变体的服务器定义经既有各应用写入通道做格式转换后写入。成败不再取决于数据库 id 查找，杜绝静默失效；数据库有记录时同步其启用标记（纯辅助）。
3. 惰性建档回收站：首个对纯磁盘行的 toggle 若无数据库记录，先落一条 spec 副本；行在所有应用灭灯后从列表消失，该记录仅存作再启用的内容来源，不单独显示。
4. 编辑磁盘行：以变体名称与内容预填表单，消灭空表单 + `disk:` 前缀怪 id；保存语义为写入勾选应用、从未勾选的既有实例中移除。
5. 前端 mergeDiscoveredMcp 随之调整：行操作身份来自变体本身；描述/标签等展示元数据的按名借用保持不变。

## Acceptance criteria

- [x] 夹具：同一逻辑 spec 的 Claude JSON 与 Codex TOML 形态聚合成一行；env/key 不同的同名项分为两行
- [x] 磁盘行任一应用图标启停即时落到该应用配置文件，行状态随盘刷新；不再有无反应点击
- [x] 磁盘行点编辑打开预填表单，标题为磁盘条目名
- [x] 唯一实例全部灭灯后，可凭惰性建档的副本重新点亮恢复
- [x] 单应用写入失败不改动其他应用配置（沿用现有写入通道的失败边界）
- [x] 新增/编辑时的唯一性检查同时考虑磁盘条目名
- [x] Rust 夹具单测 + 前端 mergeDiscoveredMcp / 面板 vitest 全绿；`pnpm typecheck && pnpm format:check && pnpm test:unit` 与后端 fmt/clippy/test 门户全绿

## Blocked by

None - can start immediately
