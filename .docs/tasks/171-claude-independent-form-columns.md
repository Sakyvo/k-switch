Status: review

## Parent

`.docs/tasks/166-pi-compat-and-provider-layout-anchor.md`

## What to build

按用户给定分组重排 Claude 添加/编辑供应商表单为独立左右纵列，消除每行共享高度的联动。保留现有字段与模型角色行为，不让抽象的动态块规则推翻高级选项在左的明确决定。

## Acceptance criteria

- [ ] 供应商名称占满宽；左列依次为适用的 OAuth/模板变量、baseUrl、API Key、高级选项；右列依次为模型映射、默认兜底模型；模型测试配置位于两列下方通栏。
- [ ] 高级选项保持原折叠交互，只含 API 格式与认证字段；展开/收起不会推移右列模型映射或造成跨行空洞。
- [ ] 模型映射保留 Fable/Opus/Sonnet/Haiku、显示名/实际请求、1M 选项、一键设置及拉取；兜底模型不被折叠进高级选项。
- [ ] baseUrl 提示保持与端点字段归组；预设/官方/OAuth/云供应商的条件字段保持原有可用性，不因重排丢失草稿或改变保存结果。
- [ ] ≥1000px 等宽双列；<1000px 按名称、左列、右列、测试配置堆叠；右侧留白允许，不增加 sticky、固定高度或独立滚动。
- [ ] 已移到顶栏的配置管理入口保持唯一；模型测试配置仍使用原保存路径，测试目标与运行模型语义不变。
- [ ] 组件交互及保存回归通过；离屏可测时验证断点两侧及展开前后右列位置，否则将视觉测量列为人工验收。
- [ ] 完成项目规定检查及相应 release 交付刷新，三语资源和既有字段含义无回归。

## Blocked by

- `170-provider-config-header-icon.md`

## Verification

后台实现与门禁已完成，逐项证据见 `.docs/verification/166-176.md`。release 安装包重建受本机提交内存耗尽阻塞（多个并行 Pi 会话占满 29.37/29.75 GiB 提交上限），交付区未刷新，故本卡停在 `review` 而不是 done：需在可用内存下按 `.docs/spec/build-output.md` 重建并完成人工验收。
