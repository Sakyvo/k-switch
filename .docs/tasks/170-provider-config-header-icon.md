Status: review

## Parent

`.docs/tasks/166-pi-compat-and-provider-layout-anchor.md`

## What to build

把 Claude/Codex/Gemini 已有配置管理入口从供应商表单移到顶栏，位于关闭按钮前，只显示原有配置图标。扩展现有面板动作插槽和配置管理入口，而非复制一套子页；添加与编辑两条路径都能打开、编辑和关闭原配置管理子页。

## Acceptance criteria

- [ ] 三个应用的添加/编辑顶栏均为返回、标题、配置管理图标、关闭；正文中不再存在重复配置管理按钮。
- [ ] 配置管理入口无常驻文字、说明或箭头；保留可访问名称与 hover/focus 提示，中英日一致，按钮可点击且不受窗口拖拽区影响。
- [ ] 仍打开原供应商配置/通用配置/有效配置子页，Tab 行为和数据来源不变；初始化未就绪时不能打开失联的编辑器。
- [ ] 子页关闭、返回、Escape 不误关外层表单；未修改、改回原值、实际修改、放弃修改等脏检路径保持原语义。
- [ ] 配置修改回到主表单后仍可提交；保存失败不丢草稿，不因入口搬移触发额外写盘或丢失编辑器状态。
- [ ] OpenCode/OpenClaw/Hermes 不新增不存在的通用配置子页；pi 顶栏及其它 FullScreenPanel 调用方行为不变。
- [ ] 行为测试覆盖三个应用的添加/编辑入口、无重复入口、子页返回和保存/放弃；复用既有控件，不引入新的视觉变体。
- [ ] 通过项目规定检查及相应 release 交付刷新；顶栏拖拽/视觉等前台项列入人工验收。

## Blocked by

None - can start immediately.

## Verification

后台实现与门禁已完成，逐项证据见 `.docs/verification/166-176.md`。release 安装包重建受本机提交内存耗尽阻塞（多个并行 Pi 会话占满 29.37/29.75 GiB 提交上限），交付区未刷新，故本卡停在 `review` 而不是 done：需在可用内存下按 `.docs/spec/build-output.md` 重建并完成人工验收。
