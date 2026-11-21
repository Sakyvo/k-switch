# 073-pi-model-test-codex-path.md

Status: review

实现与后台验证已完成（映射单测 + 瞬时 Provider 形状单测全绿）；最后一条「真实 pi 环境下模型测试可用」属前台人工验收，见交付包。

## Parent

`002-pi-polish-and-sessions-anchor.md`

## What to build

修复 pi 供应商内的模型可用性测试：当前 `pi_check_model` 把请求伪装成 OpenCode 供应商，被 ai-sdk 报「options.baseURL 缺失」，完全无法 worked。改为直接复用 Codex 的流式测试路径：调用 `StreamCheckService::check_with_retry` 时把应用类型改为 Codex，瞬时 Provider 的 settings_config 按 Codex 适配器的解题规则写（`base_url` 写基本 URL,`apiKey` 定义提取分支 #3)；流式方法、超时/重试配置、鉴权掩码提示文字词不动。

- 与 059 相同约束：结果 DTO 不回显 API key;`!` 前缀命令形态凭据按字面值测试并追加「已按字面值测试」提示标记。
- 仅后端一处 tiermination：不改前端模型测试按钮或面板不动。

## Acceptance criteria

- [ ] commands/pi.rs 中测试路径使用 `AppType::Codex`
- [ ] 瞬时 Provider 的 settings_config 同时写 `base_url` 与 `apiKey`（不再走 OpenCode options 形态）
- [ ] 新 Rust 单测断言 dispatch 端点以及 settings 形态（不联网）
- [ ] 在真实 pi 环境下发模型测试可用（人工复核；若远程号段端到端打开失败仍归类会员网络而非此卡范围）
- [ ] lint / typecheck / 测试门户全绿

## Blocked by

None - can start immediately
