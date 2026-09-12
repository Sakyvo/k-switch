Status: done

## Parent

.docs/prd/2026-08-19-layered-editor-save-fidelity.md

## What to build

在 `ProviderForm` 提交出口为用户可见的"保存保真度"建立回归护栏:驱动表单模拟"用户在路由区编辑配置后立即保存",断言最终提交的 `settingsConfig` 保留丢失前会消失的路由字段。这是本文档修复目标(端点 / 路由表保存后消失)的验收证明。

不依赖被测实现细节(不关心内部是 ref 还是缓存),只断言外部行为——用户编辑的内容被完整保存。单个 seam 覆盖三个 app。

## Acceptance criteria

- [x] Codex 用例:路由区含 `[model_providers.custom]`(base_url / 凭据)时,编辑后立即保存,提交配置保留完整路由表。
- [x] Claude 用例:路由区含 `env.ANTHROPIC_BASE_URL` 时,编辑后立即保存,提交配置保留该端点。
- [x] 断言只针对提交的 `settingsConfig` 外部内容,不触及编辑器内部实现。
- [x] 既有编辑器测试(Codex / Claude / Gemini)继续通过,无回归。

## Blocked by

- `039-provider-save-from-editor-split.md`