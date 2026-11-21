Status: review

## Parent

`.docs/tasks/166-pi-compat-and-provider-layout-anchor.md`

## What to build

把 pi 供应商兼容性从二态复选框改为可往返磁盘的三态 Select，新增输出上限字段选择，按 API 显示适用项，并让隐藏与未知 compat 字段在保存后完整保留。使用现有控件和 tooltip 风格；本切片不注入新建默认集。

## Acceptance criteria

- [ ] 五个布尔项能区分缺失/true/false，分别显示自动/支持/不支持；切回自动后保存并重新打开，磁盘中确实没有该键。
- [ ] maxTokensField 可选自动、max_tokens、max_completion_tokens；非默认选项准确写盘，自动删除键，不生成布尔替代值。
- [ ] openai-completions 显示六项；openai-responses / azure-openai-responses 只显示 developer role；anthropic-messages / google-generative-ai 不显示本兼容区块。切换 API 不删除已存在的隐藏键。
- [ ] 编辑一个已展示项再保存，thinkingFormat、requiresReasoningContentOnAssistantMessages、嵌套/非布尔未知子键及模型级 compat 均保留原值；空 compat 不补造支持项。
- [ ] 已有供应商缺失键显示自动，不用默认推荐值覆盖磁盘；不计算或展示推测的 pi 运行时支持状态。已有但无法表示的值不静默改成 false 或删除。
- [ ] 六项均有 hover/focus 说明，中英日齐备；准确区分请求字段、角色选择和响应结束检查，不宣称关闭 developer role 零损失或任意端点均兼容。
- [ ] 组件保存链与持久化往返测试覆盖三态、API 过滤、隐藏/未知字段保真及模型覆盖；不使用真实凭据。
- [ ] 完成项目规定检查及相应 release 交付刷新；只能前台验证的视觉项列入人工验收，不提前记为通过。

## Blocked by

None - can start immediately.

## Verification

后台实现与门禁已完成，逐项证据见 `.docs/verification/166-176.md`。release 安装包重建受本机提交内存耗尽阻塞（多个并行 Pi 会话占满 29.37/29.75 GiB 提交上限），交付区未刷新，故本卡停在 `review` 而不是 done：需在可用内存下按 `.docs/spec/build-output.md` 重建并完成人工验收。
