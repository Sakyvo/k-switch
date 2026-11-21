Status: done

## Parent

`.docs/tasks/006-model-form-polish-anchor.md`

## What to build

- Codex 供应商表单「Codex 模型菜单映射」处：把左右两列的 **aria-label 与 placeholder** 改成「显示模型」「实际模型」（对应 i18n 三语），不再自硬编码模型名；左右两列输入框保持手动输入（已是现状，不改行为）；说明文案保持现文案（已足够清汕）。
- Claude 供应商表单「高级选项 → 模型映射」区：「显示名称」列删除 o hardcoded placeholder（「例如 DeepSeek V4 Pro」i18n 示活），保留现有 fallback = 实际请求模型列 non-empty 时 placeholder 由其担的行为。

## Acceptance criteria

- [x] Codex 菜单映射区左列 aria-label/placeholder =「显示模型」、右列 =「实际模型」（三语）。
- [x] Claude 模型映射区「显示名称」列在无实际请求模型时 placeholder 不存在。
- [x] 两个 input 的空状态可以正常保存（对应 env 键不写入）。
- [x] 前端 `npx tsc / prettier / vitest` 产物与侧边位无一差异。

## Blocked by

- 无
