# 000-ui-align-and-usage-removal-anchor.md

Status: anchor

## Problem

K Switch 已完成更名批次（050–053）与 pi 接入批次（054–059），当前主页与 pi 页的视觉风格、卡片密度、徽章体系与上游 3.20.3 存在肉眼可见差异，pi 供应商表单仍是 `max-w-2xl` 窄对话框（Codex 供应商已用 FullScreenPanel 子页面）。同时 fork 的用户不需要 token 使用统计功能：它是最重的可选功能（请求日志、用量趋势、定价表、会话同步入库），**且已保留的统计表也要物理删除**。

## Decisions

1. **视觉跟随边界：本地优先**（grill Q2=A、Q8=a/b/d）。对齐上游 3.20.3 的卡片密度、徽章体系、切换器胶囊样式；与 fork 特色冲突处保留我们的（健康/故障转移/BYOK 额度徽章、Pi 供应商母配置磁盘直读、无启用开关等不动）。
2. **pi 切换器排序** 移到 Codex 后、Gemini 前（`ALL_APPS` 与可见性设置列表同步）。
3. **pi 供应商表单子页面化**（Q6）：放弃 `max-w-2xl` 对话框，改用与 Codex 供应商编辑同款的 `FullScreenPanel`，表单 + 模型管理并入子页；pi 列表卡片样式与主页统一，编辑/删除改为图标按钮。
4. **模型元数据徽章只在子页显示**（Q7）：pi 列表卡片不出现上下文长度/图像输入徽章；子页模型行显示并**支持编辑**（半隐藏功能的调整入口在子页，Pi 模型初值仍自动注入）。
5. **token 使用统计整体移除**（Q5=A+删表、Q10 确认）：删 UI（设置页 Usage tab、`UsageDashboard` 组件树、顶栏统计入口按钮、`settingsDefaultTab="usage"` 跳转）；停采（`usage.rs`/`usage_stats.rs`/`session_usage*.rs`/代理层用量提取）；**v14 迁移 DROP** 四张表 `proxy_request_logs`、`model_pricing`、`usage_daily_rollups`、`session_log_sync`（升级时数据随表删除）。决策依据与备选见 `.docs/adr/0009-remove-token-usage-statistics.md`。
6. **保留不误删**：BYOK 用量查询脚本及其卡片额度徽章、模型测试目标面板、会话浏览（ADR 0005 磁盘直读）、上游认证/额度徽章、Skills/MCP/代理/故障转移。

## Out of scope

- 窗口尺寸调整（沿用 1000×650）。
- 上游徽章体系中的新功能内容本身（故障转移优先级 UI 等上游新增能力不回移，ADR 0002 边界不变）。
- 重命名馀尾（053 的仓库目录物理改名仍是人工项）。
- pi 页其余 watch/修复模式语义（ADR 0008 已定）。
- 任何统计数据的导出措施（ADR 0009 明确拒绝）。

## Testing strategy

- **060/061/062**：前端 `vitest`：切换器顺序与可见性断言；pi 卡片样式快照/类断言；卡片密度变更不破坏既有拖拽语义（Pi 供应商母配置磁盘直读不变）。
- **063**：子页面 `FullScreenPanel` 渲染测试；子页模型行含上下文窗口/输入类型显示与编辑；列表卡不含这些徽章。
- **064**：设置页 tabs 断言（无 Usage tab）；顶栏无统计入口；`settingsDefaultTab` 无 `"usage"`；`tsc --noEmit` 证明 UsageDashboard 树已无引用。
- **065**：后端迁移测试 v13→v14：四张表不存在、启动正常、未知更高版本仍拒绝读取（ADR 0003 规则不破）；`instanceless_integration` 与 official migration 套件保持绿；`backup`/export 路径不再引用已删表；会话浏览仍从磁盘直读（若此前读 `session_log_sync` 则回退直读）。构建级 gate：`cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks`、`tsc --noEmit`、`prettier --check`、`vitest run` 全绿。
