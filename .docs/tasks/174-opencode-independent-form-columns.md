Status: review

## Parent

`.docs/tasks/166-pi-compat-and-provider-layout-anchor.md`

## What to build

把 OpenCode 普通供应商添加/编辑表单分为连接参数左列、可增删配置右列，保留现有 JSON 编辑及保存能力。复用已有布局方式，不扩展通用配置产品范围。

## Acceptance criteria

- [ ] 名称和既有身份字段保留；左列依次为 npm 包、baseUrl、API Key；右列依次为额外选项、模型列表。
- [ ] 右列增删额外选项或模型不会推移左列字段；编辑器可正常使用，无固定高度裁剪、嵌套滚动或为了配平迁移区块。
- [ ] 原配置 JSON 编辑仍可访问，保留现有双向同步、校验、未知字段与保存结果；不新增通用配置/有效配置子页或空配置管理图标。
- [ ] ≥1000px 等宽双列，<1000px 按名称/身份、左列、右列、其余原有内容堆叠。
- [ ] 添加/编辑、模型拉取/增删、额外选项修改与保存回读测试通过；OMO/OMO Slim 专用分支不被普通供应商布局破坏。
- [ ] 完成项目规定检查及相应 release 交付刷新；前台视觉验收集中记录。

## Blocked by

- `173-gemini-single-column-form.md`

## Verification

后台实现与门禁已完成，逐项证据见 `.docs/verification/166-176.md`。release 安装包重建受本机提交内存耗尽阻塞（多个并行 Pi 会话占满 29.37/29.75 GiB 提交上限），交付区未刷新，故本卡停在 `review` 而不是 done：需在可用内存下按 `.docs/spec/build-output.md` 重建并完成人工验收。
