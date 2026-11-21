Status: anchor

## Problem

批次 012 后，K Switch 仍有品牌色残留、托盘快速显示语义反向、动画开关未覆盖设置 Tab、供应商表单重复入口与布局不一致、Pi 模型显示名位置不合理，以及 Claude/Codex 配置子页未修改即误报脏状态的问题。本批次把这些用户可见问题收敛为一致的黑红白品牌、配置入口与表单语义。

## Decisions

- Logo 白色区域改为米白色 `#EDE6D6`；黑色、Kaiser 红、透明区域保持不变，并重新生成全平台图标。
- 普通蓝色/绿色/emerald/violet 改为黑色或红色；普通橙色改 Kaiser 红；URL、模型链接、外部链接保持蓝色；destructive 语义保持原红色。
- 选中供应商卡片保留渐变但使用红色，hover 使用黑色。
- 托盘左键开关反转：开启直接打开并聚焦主窗口，关闭显示菜单；右键不变。
- pageAnimations 关闭时所有页面和设置 Tab 的 Framer Motion 过渡即时完成；加载类动画与 hover 色彩过渡保留。
- Claude/Codex/pi 统一使用居中的中间宽度；供应商双列使用统一网格起点。
- Claude/Codex 旧的重复档案入口移除，档案能力从三条按钮入口进入；三条入口统一为“供应商配置 / 通用配置 / 有效配置”。
- Claude/Codex 字段与模型映射按用户界面规格调整；Pi 移除扩展 JSON UI 但透传未知字段，模型原名与可选显示名分离。
- Claude/Codex 配置子页以规范化磁盘源文本为 dirty 基准，未修改不得提示，修改后必须提示。

## Out of scope

- 不删除通用配置档案后端能力、数据、迁移或管理子页。
- 不改变 Pi 的 `defaultProvider`、`defaultModel` 或 models.json 磁盘真相模型。
- 不把 URL/外部链接改为黑色，不改变 destructive 错误/删除语义。
- 不用固定高度强制对齐动态模型列表；不维护三套专属全屏宽度。

## Testing strategy

- 先为每个切片补最小 RED 测试，再实现并跑受影响组件、i18n、Rust 逻辑测试。
- 前端门禁为 typecheck、Prettier、Vitest；后端涉及 Rust 时跑 fmt、clippy 与 cargo test。
- 批次收尾重建 NSIS 安装包，原子刷新 app/installer delivery，并运行 verify.ps1。
