Status: done

## Parent

006-drag-feel-and-model-picker-anchor.md

## What to build

新增统一「选择模型」弹窗组件(`ModelSelectDialog`,共享入参 `mode: "single" | "multi"`),替换现有的两个入口:

- Codex 等共享 `ModelInputWithFetch` 的「下载」/失败时右侧箭头点击 —— 不再用内联 DropdownMenu 浮层,改为打开弹窗。
- pi 的「获取模型列表」触发器 —— 不再用 Popover,改为打开弹窗。

弹窗内容:

- 标题:「选择模型」(`common.selectModelTitle` 三语)。
- 搜索框在最上,按模型 ID 过滤(**大小写不敏感**),仅在有内容时右侧出现 `X` 清除图标(图标按钮)。
- 列表**字母序排序**,**大小写敏感**(`GLM-5.2` 与 `glm-5.2` 都出现且是不同项),可滚动。
- **单选**(claude/codex 以及一切走 ModelInputWithFetch 的场景):点一项 → 回填「模型名称」输入值 → **直接关闭**,无取消/确定按钮;Esc 或点击外部仍关闭。
- **多选**(pi 的「获取模型列表」):每行复选框,勾选后以**序号**(1、2、3…)作为视觉指示而非勾号,序号=勾选顺序;点「确定」后按勾选顺序依序加入模型行;点「取消」关闭不加入;再点已勾项取消勾选并重新统计。

单选模式打开即请求或使用已传 `models`;多选模式每次打开也是同一份模型清单,只是交互为多选。

## Acceptance criteria

- [ ] `ModelSelectDialog` 结构重生:三语标题、搜索框、`X` 清除、序号勾选;单选选中即回填+关闭(断言底部无按钮)。
- [ ] PiModelsEditor 的「获取模型列表」改为多选弹窗;勾 2、4 项显示「1」「2」,确定之后再入两行;Esc/点外关闭。
- [ ] CodexFormFields / GeminiFormFields / HermesFormFields / OpenClawFormFields / OpenCodeFormFields / ClaudeDesktopProviderForm / ClaudeFormFields 的「获取」/下拉箭头点击改为单选弹窗 + 回填,原内联 DropdownMenu 移除(结构断言不存在)。
- [ ] 搜索大小写不敏感:输入 `GLM` 应列出 `glm-5.2` 与 `GLM-5.2`(两项均现);输入其余零匹配时显示「无匹配」(`common.selectModelNoMatch` 三语)。
- [ ] 排序大小写敏感(断言 `GLM-5.2` 与 `glm-5.2` 同列、次序按默认 localeCompare 行为,不合并)。
- [ ] Esc 或点击外部关闭(二式均测)。
- [ ] Codex OAuth、Gemini、Hermes 等现有「获取」按钮电路(现存于共享 ModelInputWithFetch 中)经弹窗后仍可回填/纳入缓存不回归。
- [ ] i18nParity 覆盖新键。

## Blocked by

None - can start immediately