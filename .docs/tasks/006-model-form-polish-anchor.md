Status: anchor

## Problem

三条并行的表单体验问题，加一个跨批挂账：

1. **Claude「高级选项 → 模型映射」按保存后回来消失**：表单里填的默认/角色映射（haiku/sonnet/opus/fable + 显示名称 + 1M）保存后重进表单时全部变空，且「实际请求模型」显示已填的 model 值却不匹配 claude_desktop_config 的写入链路（疑似 handleSubmit claude 分支组装 settingsConfig 时覆盖了 useModelState 的 env 更新）。
2. **UI 文案问题**：Claude 模型映射区「显示名称」列、Codex 模型菜单映射区的输入框 placeholder 仍是「例如 DeepSeek V4 Pro」「gpt-6-astra」「grok-4.5」这类模型名硬编码，用户要求移除（点单时也点了不应自动推荐）。
3. **codex 文件报错**：`~./codex/config.toml` 里 `[model_providers.custom]` 段缺 `name = "custom"`（连带缺 `wire_api` / `requires_openai_auth`），编码版本启动阶段报错（实证已解决）。

## Decisions

收敛于 2026-10-03 grill：

- **模型映射保存 bug**：TDD 定位丢失路径（useModelState → handleSubmit claude 分支），修好 `env.ANTHROPIC_DEFAULT_*` 键的 persistence；同时查「显示名称」列是否被移交。
- **③Cluade「显示名称」列 placeholder**：直接删（「例如 DeepSeek V4 Pro」i18n ill 硬编码）；保留现有的「当实际请求模型列有值时，placeholder 交由实际值接管」行为。
- **Codex 模型菜单映射的两列**：列标题改「显示模型」「实际模型」，左右输入框的 placeholder 从硬编码模型名改成对应列标题自身（框架 placeholder 当列名用）；手动输入即是本来行为，不上下拉候选。
- **084 卡闭环**：直接针对 lib 磁盘文件（`~./codex/config.toml`）手动补 `name` / `wire_api` / `requires_openai_auth` 三键，降级后验收；K Switch 乳合链兜底（写前合成）放在本批一并落地（防编码的下次、防新配置文件）。

## Out of scope

- 不引入任何下拉/自动推荐候选；
- 不动 Claude 模型映射中 1M 声明开关逻辑；
- 不改全局默认模型选择控件（在 085 决赛中已定为手动输入组合框）；
- 不重写 ~/.codex / settings 等非数据库文件。

## Testing strategy

- 模型映射 bug：先写红测试「保存一经 settingsConfig 里的 ANTHROPIC_DEFAULT_FABLE_MODEL,_NAME，打开表单调完后字段仍读」；后绿（修 handleSubmit + useModelState 位置）。
- 列标题/placeholder：msw-dom 断言列标题文本 + placeholder 不存在模型名硬编码。
- 084 后端合成：现有测试用例表、mutated provider 配置断言输出含 `name = "custom"`。
- 从磁盘点验证 codex 用户启动不再报错（手动的开关即可）。
