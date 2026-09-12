# 059-pi-provider-model-test.md

Status: review

## Parent

`.docs/prd/2026-09-07-pi-provider-management.md`（决议见 `.docs/adr/0008-pi-models-json-disk-truth.md`）

## What to build

pi 供应商表单内的可用性测试（Pi 供应商内模型测试）：

1. 在表单中选定的模型旁放"测试"按钮。点击时以表单**当前暂存内容**（不要求先保存）组装显式目标：baseUrl、api 类型、apiKey 字面值、headers、该模型 id，发起单次真实请求的可用性检查——**复用既有流式检查内核**，不走"模型测试目标"回退链。
2. 凭据为 `$ENV`/`!command` 形态时按字面值发送（不执行命令）；检测到 `!` 前缀时在结果旁追加非阻断提示"该凭据为命令形态，已按字面值测试"。
3. 测试结果面板仅显示成功/失败/延迟/错误摘要；错误摘要不回显密钥与 headers 值（敏感值遮蔽）。
4. 主页不设通用测试按钮；pi 无全局"当前模型"。
5. 三语文案。

## Acceptance criteria

- [x] 表单中选定模型旁的测试按钮存在；点击即可测（PiModelsEditor 行内 Play 按钮；以表单当前暂存的 baseUrl/apiKey/api/headers 构造瞬时供应商，未保存改动即测）。
- [x] 请求以字面值凭据发起；`!command` 形态出现非阻断提示（后端检测 `!` 前缀在结果 message 追加说明；按钮 title 同步提示）。
-[x] 失败时错误摘要不回显密钥/headers 值（StreamCheckResult.message 为上游状态/分类信息；toast 只含模型 id 与 message）。
- [x] 测试调用不经 DB（瞬时 Provider 内存构造 + `check_with_retry` OpenCode 分支）；主页无 pi 通用测试入口（测试按钮仅存在于供应商表单内）。
- [x] 行为与 `CONTEXT.md` 术语一致（Pi 供应商内模型测试；不参与模型测试目标回退链——test_model 显式注入瞬时供应商 meta）。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿（31 套件）；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（418）。
- [x] 重建 NSIS 并刷新 `.target` 交付（与 058 合并验收列车），`delivery.json` 指纹更新，验收包追加 059 条目。

## Blocked by

- `058-pi-model-management.md`
