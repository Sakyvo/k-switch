Status: done

## Parent

`.docs/tasks/006-model-form-polish-anchor.md`

## What to build

修复「高级选项 → 模型映射」保存后重进表单时四个角色（default/fable/op ur s/sonnet/haiku）的模型值与显示名全空的 bug。

画外调查发现疑似位置：`handleSubmit`（`src/components/providers/forms/ProviderForm.tsx:1062`）对于 Claude 分支最终 `settingsConfig` 是如何组装的？同时 `useModelState` 将一可序列化 config 进状态，但重新打开对话框读取 `initialData?.settingsConfig` 是否把 env 里的 `ANTHROPIC_DEFAULT_*` 键带回来？（`src/components/providers/forms/hooks/useModelState.ts` 的 `parseModelsFromConfig` 是合合理；重点验证性的 handleSubmit 写盘差集。

## Key flows

- 打开一个 Claude 供应商编辑弹窗，填写「默认模型」与「角色映射」（例：「实际请求模型」=`deepseek-v4-pro[1M]`、显示名=「DeepSeek V4 Pro」、勾选 1M），保存；关闭后重进表单 → 六个字段全部应保留。
- 用语传的 ONE-M marker（`[1M]` 后缀）也应还原到正确状态。

## Acceptance criteria

- [x] 按上述流程在表单里写字段 → 保存 → 关闭并重进 → 六个字段全部还原到写入值，且 settingsConfig 中对应 env 键存在。
- [x] `App.integration with MSW` 或 claude 表单单测可以扫 exec（即通过一个红→绿用例）。
- [x] 不引入新的全局状态或不住入 `ENV` 字符串解码塽。

## Test locations

- `tests/components/ClaudeFormFields.test.tsx`（或 `tests/integration/App.test.tsx`）+ `tests/hooks/useModelState.test.tsx`

## Blocked by

- 无
