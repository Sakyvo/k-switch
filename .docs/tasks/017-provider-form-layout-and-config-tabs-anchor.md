Status: anchor

## Problem

批次 016 后，供应商表单仍有排版与层级问题：Claude 高级选项包住了模型映射、模型角色文字未居中、1M 重复显示；Codex 的模型名称仍使用具体模型 placeholder；主页配置管理入口与配置管理子页 Tab 宽度不符合双列布局；多处用户可见具体模型名 placeholder 与说明需要移除。

## Decisions

- Claude/Codex 供应商名称独占整行，base URL/API Key 为第一组双列，底部对齐；base URL 提示留在左列下方。
- Claude 高级选项保留可折叠标题，仅包含 API 格式、认证字段；模型映射独立于高级选项。
- Claude 模型角色 badge 灰底保留，文字水平/垂直居中；模型映射不超过右侧半列；表头保留 `1M`、每行保留 checkbox，移除 checkbox 右侧重复 `1M`。
- Claude 文案“实际请求模型”改为“实际请求”。
- Codex “模型名称”只改 UI 文案为“默认兜底模型”，内部字段名和数据结构保持兼容；模型映射在左侧，默认兜底模型与配置管理在右侧。
- 主页配置管理为右侧单列宽度，不跨双列；子页面三个 Tab 等宽并占满内容宽度。
- 清除用户可见的具体模型名 placeholder 及其下方说明；文档、测试 fixture、画像资料中的真实模型示例不改。

## Out of scope

- 不删除整流器。
- 不改变配置管理、通用配置、有效配置的数据语义。
- 不跨列铺满主页配置管理按钮；不做数据库迁移或内部字段重命名迁移。
- 不改变 URL、外链、健康状态和 destructive 颜色语义。

## Testing strategy

- 每张切片先补 RED，再实现并跑受影响组件测试。
- 前端门禁：tsc、Prettier、Vitest；本批不预期修改 Rust。
- 批次收尾重建 NSIS 安装包，原子刷新 app/installer delivery，并运行 verify.ps1。
