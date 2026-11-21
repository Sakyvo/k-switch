Status: review

## Parent

`.docs/tasks/166-pi-compat-and-provider-layout-anchor.md`

## What to build

把 Hermes 供应商表单分为连接参数左列、模型与高级设置右列，完整保留模型顺序、展开编辑、请求间隔和配置保存流程。

## Acceptance criteria

- [ ] 名称和既有身份字段保留；左列依次为 API 模式、baseUrl、API Key；右列依次为模型列表（含模型内高级项）、供应商高级。
- [ ] 模型增删/行内展开与供应商高级展开不会推移左列；请求间隔、模型名称/ID、上下文等值不因折叠或列布局变化丢失。
- [ ] 原 JSON 编辑、校验及保存回读保真；模型顺序与首模型默认语义不变，不新建通用配置/有效配置子页。
- [ ] ≥1000px 等宽双列，<1000px 按名称/身份、左列、右列、其余原有内容堆叠；不新增 sticky 或固定高度。
- [ ] 添加/编辑、模型操作、请求间隔和保存失败恢复测试通过；共用表单改动对 pi、Claude Desktop 及专用预设路径无回归。
- [ ] 完成项目规定检查及相应 release 交付刷新；与前序切片合并人工验收清单，待人工项保留 review，不把本卡完成视作整批已验收。

## Blocked by

- `175-openclaw-independent-form-columns.md`

## Verification

后台实现与门禁已完成，逐项证据见 `.docs/verification/166-176.md`。release 安装包重建受本机提交内存耗尽阻塞（多个并行 Pi 会话占满 29.37/29.75 GiB 提交上限），交付区未刷新，故本卡停在 `review` 而不是 done：需在可用内存下按 `.docs/spec/build-output.md` 重建并完成人工验收。
