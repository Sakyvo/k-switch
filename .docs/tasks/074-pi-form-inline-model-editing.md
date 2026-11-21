# 074-pi-form-inline-model-editing.md

Status: done

## Parent

`002-pi-polish-and-sessions-anchor.md`

## What to build

把 pi 供应商表单的模型区重做，直接按上游 3.20.3 的形态移植：

- 每行模型行内编辑：模型 ID 和显示名称直接作为可见输入框，无需弹窗；行右侧展开箭头丁。
- 展开后行内出现结构字段：支持扩展思考（switch）、支持图片输入（switch)、上下文长度（数字）、最大输出 Token（数字）、思考档位（逐档映射编辑器——照搬上游：七档 off/minimal/low/medium/high/xhigh/max，逐档可编辑各自映射文本，未写值显示「Pi 默认」)。
- 列表上方/`添加模型`按钮：与上游 当前形态一致——「获取模型列表」（沿用 054 的拉取语义，预选多选）+ 手动输入添加；都透出/缺省按 pi 模型初值（070 fallback / 否决名单规则不动摇）注入初值。
- 删除原组件 `ModelEditDialog`(JSON 双格弹窗）与 `AddModelsDialog`（拉取多选），行为合并归行内/添加流程；上游同款的底部「配置 JSON」兜底区不动；表单其余字段不动。
- 缺失 i18n 键补齐：`pi.model.*` 三语全套（当前版本已出现裸 key 漏出）。

## Acceptance criteria

- [ ] 模型行内可编辑名称与 ID，展开行能编辑 4 个结构化字段与逐档映射；保存后模型原样落盘（未知额外字段保 "JSON 兜底" 透传不变）
- [ ] 思考档位的逐档值覆盖与「Pi 默认」还原两种状态都正常（含新增模型 initial 值 = 五档恒等映射）
- [ ] 获取模型列表/手动添加沿用语义；新增模型应用初值（图像否决名单例外）不变源地入库阵
- [ ] `ModelEditDialog` / `AddModelsDialog` 撤出并引用清除干净
- [ ] vitest 覆盖表单级别用例：`pi.model.*` 键在 zh/en/ja 齐全
- [ ] 门户全套绿地

## Blocked by

None - can start immediately
