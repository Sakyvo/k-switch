Status: review

## Parent

`.docs/tasks/166-pi-compat-and-provider-layout-anchor.md`

## What to build

使 Gemini 添加/编辑供应商表单保持完整单列，不因共用表单容器的双列规则出现空右栏。沿用已迁移的顶栏配置管理入口和现有 Gemini 保存流程。

## Acceptance criteria

- [ ] 宽窄窗口均为单列：名称、适用的 OAuth 提示/端点/密钥、模型及既有模型测试配置按原阅读流程展示，不生成无内容右栏。
- [ ] 配置管理入口只在顶栏显示图标，仍可往返原配置子页；草稿、脏检及配置保存结果不变。
- [ ] 拉取模型、手动输入、端点工具及官方预设条件保持原行为，重排不引入额外写盘。
- [ ] 添加/编辑、模型选择与配置保存回归通过；共用容器不改变 pi 和其它应用布局。
- [ ] 完成项目规定检查及相应 release 交付刷新；需要前台观察的布局项列人工验收。

## Blocked by

- `172-codex-independent-form-columns.md`

## Verification

后台实现与门禁已完成，逐项证据见 `.docs/verification/166-176.md`。release 安装包重建受本机提交内存耗尽阻塞（多个并行 Pi 会话占满 29.37/29.75 GiB 提交上限），交付区未刷新，故本卡停在 `review` 而不是 done：需在可用内存下按 `.docs/spec/build-output.md` 重建并完成人工验收。
