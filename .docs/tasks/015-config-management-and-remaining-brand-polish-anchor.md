Status: anchor

## Problem

批次 014 后仍有残留蓝色操作按钮；Claude/Codex 的 Base URL 提示条位置不符合字段语义；主页的供应商配置、通用配置、有效配置入口重复且内容重复；有效配置为空；配置子页未修改退出仍误报 dirty。

## Decisions

- 操作型蓝色按钮和选中型控件统一使用 primary 黑白令牌；URL、外部链接、OAuth 链接、模型链接保留蓝色；健康/在线/接管绿与 destructive 红保留语义。
- Base URL 提示紧跟 Base URL 输入框下方，位于左列且宽度一致，黑底白字。
- 主页只保留右侧单一“配置管理”入口；进入统一 FullScreenPanel，顶部为返回与“供应商配置 / 通用配置 / 有效配置”Tabs。
- 三个 Tab 各自只显示对应内容：供应商主配置、独立通用配置片段、主要配置文件只读有效结果；不重复嵌套。
- 供应商配置移除表单化快捷控件，只保留手动 JSON/TOML 编辑；既有键不自动删除。
- 有效配置只展示主要文件（例如 Codex config.toml），auth.json 等辅助文件不展示；空态必须有原因说明。
- Harness 一致性只作为开发阶段代码测试/验证要求，成品运行时不新增 Harness/API 网络验证。
- 配置管理子页建立异步数据就绪后的文件级规范化快照；未修改不提示，改回原值不提示，实际差异才提示。

## Out of scope

- 不设计多文件配置 Tabs，不展示 auth.json 等辅助文件。
- 不新增成品运行时 Harness、网络或 API Key 验证。
- 不自动删除已有快捷配置键，不删除原始编辑能力。
- 不改 URL/外链/健康状态/destructive 颜色语义。
- Pi 不加入配置管理入口。

## Testing strategy

- 每张切片先补 RED 测试，再实现并跑受影响组件测试。
- 前端门禁：tsc、Prettier、Vitest；涉及 Rust 时跑 fmt、clippy、cargo test。
- 批次收尾重建 NSIS 安装包，原子刷新 app/installer delivery，并运行 verify.ps1。
