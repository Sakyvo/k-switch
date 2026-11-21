Status: review

## Parent

`.docs/tasks/166-pi-compat-and-provider-layout-anchor.md`

## What to build

为真正新建的 pi 供应商提供可修改的兼容初值，串通打开新建表单、选择 API、修改兼容项、保存、重新读取的完整路径。既有供应商编辑和整对象复制保持磁盘原值，不套新建策略。

## Acceptance criteria

- [ ] 新建 openai-completions 草稿显示并在显式保存后写入 supportsDeveloperRole=false、supportsStore=false、supportsUsageInStreaming=false、maxTokensField=max_tokens。
- [ ] 新建 openai-responses / azure-openai-responses 只注入 supportsDeveloperRole=false；anthropic-messages / google-generative-ai 不注入这些项。
- [ ] supportsReasoningEffort 与 supportsFinishReason 的新建初值为自动，用户仍可显式修改；所有初值在保存前可选回自动，保存不得再次强制补回。
- [ ] 新建期间切换 API，仅更新尚未被用户修改的自动初值，避免把 completions 的默认项带入其它协议；用户主动选择（含自动）不被覆盖。
- [ ] 仅打开/取消新建不写磁盘；已有供应商编辑、重新打开或切换 API 不注入默认集；复制供应商保留来源所有 compat 值及缺失状态。
- [ ] 模型级 compat 不注入该策略，既有模型覆盖原样保留；不修改其它供应商或 pi 自管设置。
- [ ] 测试覆盖各 API 新建保存回读、手改优先、选回自动、API 往返、取消、既有缺失键以及复制来源的完整保真。
- [ ] 通过项目规定检查及相应 release 交付刷新；明确这是可调整的兼容初值，不以测试结果承诺任意中转站无错误。

## Blocked by

- `167-pi-compat-tristate-and-lossless-save.md`

## Verification

后台实现与门禁已完成，逐项证据见 `.docs/verification/166-176.md`。release 安装包重建受本机提交内存耗尽阻塞（多个并行 Pi 会话占满 29.37/29.75 GiB 提交上限），交付区未刷新，故本卡停在 `review` 而不是 done：需在可用内存下按 `.docs/spec/build-output.md` 重建并完成人工验收。
