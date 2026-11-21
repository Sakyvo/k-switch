Status: review

## Parent

`.docs/tasks/166-pi-compat-and-provider-layout-anchor.md`

## What to build

把 OpenClaw 普通供应商表单分为连接参数左列与模型列表右列，保持完整添加、编辑、JSON 同步及保存路径。

## Acceptance criteria

- [ ] 名称和既有身份字段保留；左列依次为 API 协议、baseUrl、API Key、User-Agent；右列为模型列表。
- [ ] 增删或展开模型只影响右列纵向布局，不推移左列；不新增配平占位、sticky 或列内独立滚动。
- [ ] 原 JSON 编辑能力保留且保存不丢未知字段；不增加通用配置/有效配置子页，不改 OpenClaw 其它管理页面。
- [ ] ≥1000px 等宽双列，<1000px 按名称/身份、左列、右列、其余原有内容堆叠。
- [ ] 添加/编辑、协议与 User-Agent 修改、模型操作以及保存回读测试通过，现有条件字段与验证不变。
- [ ] 完成项目规定检查及相应 release 交付刷新；前台视觉验收集中记录。

## Blocked by

- `174-opencode-independent-form-columns.md`

## Verification

后台实现与门禁已完成，逐项证据见 `.docs/verification/166-176.md`。release 安装包重建受本机提交内存耗尽阻塞（多个并行 Pi 会话占满 29.37/29.75 GiB 提交上限），交付区未刷新，故本卡停在 `review` 而不是 done：需在可用内存下按 `.docs/spec/build-output.md` 重建并完成人工验收。
