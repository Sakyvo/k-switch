# 063-pi-provider-form-fullscreen-subpage.md

Status: review

## Parent

`.docs/tasks/000-ui-align-and-usage-removal-anchor.md`。

## What to build

pi 供应商表单从 `max-w-2xl` 对话框改为 `FullScreenPanel` 子页面，与 Codex 供应商添加/编辑同款容器：

- 列表点击编辑/添加 → 全屏子页面打开（back 返回）；
- 表单字段（名称/密钥/baseUrl/headers/compat/api 类型）调整到子页布局，宽度充分利用；
- **模型管理并入子页**：原有的模型添加/编辑/排序交互（拖拽手柄 + 预选框 + 手输 + 拉取）在没有窄对话框空间压力的前提下重新排版；
- **模型元数据在子页显示**（Q7）：模型行展示上下文窗口、输入类型、reasoning 开关、thinkingLevelMap 摘要，编辑入口直达；这些徽章不回到列表卡；
- 原有的模型删除/复制/排序保存语义不变（保存才写盘）。

## Acceptance criteria

- [x] pi 表单 = `FullScreenPanel` 子页面：从列表进入有 back 返回，宽度 ≥ 主页内容区，不再出现窄模态挤压；
- [x] 表单字段与 Codex 面板风格一致（分组、间距、字段顺序感）；
- [x] 模型列表在子页内显示上下文窗口与输入类型等元数据，单行或紧凑行式；
- [x] 列表卡片上没有这些元数据徽章（062 决定，此处交叉验证）；
- [x] 表单其余语义（添加/编辑/保存/取消/unknown 字段 JSON 兜底）不变；
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（子页面渲染与表单提交测试）。
- [x] 重建 NSIS 并刷新 `.target` 交付（与 060-065 合并验收列车一次构建），`delivery.json` 指纹更新，验收包追加 063 条目。

## Blocked by

- `062-pi-list-cards-align-to-main-style.md`（子页与列表样式保持一致）
