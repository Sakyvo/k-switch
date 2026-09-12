# 分层编辑器保存保真度(Layered Editor Save Fidelity)

## Problem Statement

用户在分层配置编辑器(Claude、Codex、Gemini 共用)中编辑服务商路由配置与通用配置时,保存后部分路由字段会离奇消失。

具体到 Codex,用户在服务商路由区写入了 `[model_providers.custom]` 表(含 `base_url` / `experimental_bearer_token` / `wire_api` 等),保存后重新打开只剩顶层 `model_provider = "custom"`,整张 `[model_providers.custom]` 表蒸发,同时触发"非官方供应商请填写 API 端点"错误。Claude 的 `env.ANTHROPIC_BASE_URL` 也出现同样的消失现象。

用户无法在编辑界面看到任何失败迹象:界面上的路由区渲染看似正常,但保存的内容与用户编辑的内容不一致。

## Solution

修复分层配置编辑器「所见即所存」的一致性:保存 Harness 配置时,不再信任编辑器缓存回传的父级值,而是直接从编辑器当前的拆分结构(路由文本 + 通用文本)合并产出待保存配置。确保用户在编辑器里看到的、预览渲染的、以及保存落盘的,是同一份内容。

这是一次共享架构的根因修复,同时覆盖 Claude、Codex、Gemini 三个分层编辑器。

## User Stories

1. 作为 Codex 用户,我希望在服务商路由区填入 `[model_providers.custom]`(含 base_url 等)并保存后,重新打开仍能看到完整的路由表,以便端点与凭据不被悄悄丢弃。
2. 作为 Claude 用户,我希望在服务商路由区填入 `env.ANTHROPIC_BASE_URL` 并保存后,该端点不被丢弃,以便自定义端点配置稳定生效。
3. 作为 Gemini 用户,我希望保存后路由字段(如 base URL / 凭据)与编辑器内看到的一致,以便不出现"保存后少了东西"的困惑。
4. 作为用户,我希望编辑中途 TOML / JSON 语法暂时不完整时(如刚敲完表头还没写下一行),继续输入不会被静默吞掉,以便输入过程顺畅且最终保存反映我的完整内容。
5. 作为用户,我希望编辑器内容尚未成功同步到预览时能得到一个轻量的视觉提示,以便我知道预览可能过期,而不是被误导为已就绪。
6. 作为用户,我希望首次打开一个未修改的服务商后直接保存,不因为拆分尚未完成而丢失任何内容,以便简单操作安全无损。
7. 作为用户,我希望把路由字段(如顶层 `model_provider`)写入通用配置区后,归属由分层逻辑自动归位到路由区,以便不出现"写在哪层"的认知负担。
8. 作为用户,我希望保存前看到的路由区、预览区与最终写入 Harness 的文件一致,以便"所见即所存"成为可信赖的保证。

## Implementation Decisions

- **保存真相来源改为编辑器 split 结构**:`performSubmit` 保存时,不再只读取缓存的父级值(`form.settingsConfig` / `codexConfig` / `geminiConfig`),而是从编辑器当前的拆分状态(路由文本 + 通用文本)经合并命令产出待保存配置。缓存值降级为兜底备份,不再是唯一真相。
- **三个分层编辑器通过 `forwardRef` + `useImperativeHandle` 暴露最新拆分结构**(路由文本与通用文本;项目已有该先例,如 SettingsPage / PromptPanel)。emit 成功合并后,把合并结果缓存进 ref;保存时优先使用该缓存合并结果,保证预览与保存同源。
- **emit 失败不再静默无误**:保持非阻塞的输入体验,但当编辑器内容尚未成功合并回父级/预览时,在编辑器区域提供轻量视觉提示(TOML / JSON 语法不完整即预览过期),不弹阻塞 toast,不打断输入。
- **顶层路由字段归属由分层逻辑决定**:路由路径(`model_provider`、`model_providers` 等)无论写在哪个面板,拆分合并时自动归入路由区。不做额外的字段写入拦截,也不加常驻说明文字。
- **首次打开未修改即保存的安全兜底**:编辑器拆分尚未就绪时,ref 为空,保存回退到父级缓存值。首次打开未改动时缓存值即完整磁盘配置,直接存回无损;编辑中途且拆分已就绪时,保存走 split。两条路径互斥,不产生叠加丢数据窗口。
- **预览路径保持现状**:`EffectiveConfigPreview` 仍从 `routing` / `common` 对象渲染;因 emit 成功时父级与 split 同时更新且一致,emit 失败时 split(ref)即最新所以保存正确,预览与保存的一致性自然达成,无需改动预览组件。
- **复用现有合并命令**:保存时复用 `merge_provider_config_text`(路由文本 + 通用文本 → 完整配置),与编辑器 emit 的合并逻辑同一后端入口,由后端保证拆分/合并一致。

## Testing Decisions

- **单一测试 seam(最高点)**:`ProviderForm` 的提交出口 `onSubmit(payload)`,断言 `payload.settingsConfig` 保留丢失的路由字段。这是用户可见的正确性边界,一个 seam 覆盖三个 app 的保存保真度。
- **仅断言外部行为,不断言实现细节**:测试驱动表单编辑,模拟"用户编辑路由区后立即保存",断言提交的配置内容正确,而不关心编辑器内部是 ref 还是缓存。
- **测试的模块**:
  - `ProviderForm`(compose 三个 app 的保存保真度)
  - 三个分层编辑器组件(ref 暴露的最新拆分结构)
- **先例**:
  - `tests/components/ProviderFormCodexMappings.test.tsx`、`tests/components/ProviderFormClaudeProfiles.test.tsx` 在 ProviderForm 层驱动表单并断言提交 payload。
  - `tests/components/CodexConfigEditor.test.tsx` 渲染编辑器并断言分层渲染行为。
- **计划新增**:
  - `ProviderForm` 保存保真度用例:codex 路由表含 base_url、claude `env.ANTHROPIC_BASE_URL`,模拟"编辑后立即保存",断言提交配置完整。
  - 各编辑器 ref 暴露用例:编辑路由文本后,断言编辑器 ref 能取到最新内容。

## Out of Scope

- 不改变分层配置的领域模型、路由路径定义或合成/拆分语义(这些正确且无损)。
- 不改变 `EffectiveConfigPreview` 的渲染路径或来源着色。
- 不改变各 app 的后端保存/切换/迁移逻辑与事务规则(仅前端保存路径忠实读取编辑器内容)。
- 不新增编辑器"未同步状态"的常驻指示器;只保留 emit 失败时的轻量瞬时提示。
- 不处理 OpenCode / OpenClaw / Hermes / Claude Desktop 等非分层编辑器(它们不使用此分层结构)。

## Further Notes

- 根因在代码中已确认:`split`(所见)与父级缓存值(所存)是两套状态,唯一的同步通道 `emit()` 是 fire-and-forget 异步且 `catch` 静默吞错;TOML 语法中途不完整时 merge 抛错、父级不更新、保存读到陈旧缓存导致路由表蒸发。"非官方供应商请填写API端点"是陈旧缓存派生的连锁反应,随本次修复消除。
- 与既有 issue 的关系:本修复与 021(Codex 分层)、022 / 024 / 033(表单拆分与水合)同属分层配置目录,是对其保存侧一致性缺陷的收口。
- 符合「只实现 issue 与 PRD 明确范围」常驻法则:改动收敛在三个分层编辑器与 ProviderForm 的保存路径。
- 用户可见新增文案按常驻法则同时维护中文、英文、日文三种资源。