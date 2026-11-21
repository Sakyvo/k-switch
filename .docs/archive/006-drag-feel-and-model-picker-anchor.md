Status: anchor

## Problem

批次 005(便携化 + UI 统一)交付后,用户在实机上走 pi 页面与通用表单,反馈五组直观问题:pi 供应商卡片拖动有极强粘滞感(没有复用 Codex 的处理模式);pi 全局提示词占位文案仍写「当前文件不存在(显示为「无」)」冗长;pi 复制供应商没有确认弹窗(092 只覆盖了 Claude/Codex);多处下拉菜单样式不统一、hover 无手型光标;「获取模型列表」的下拉浮层应该改成统一弹窗(类似上游「选择模型」)。

本批目标:消除拖拽粘滞感、把 pi 的操作习惯与弹窗/下拉观感统一并对齐 Codex 侧,并把「获取模型列表」集中成一个统一弹窗组件。

## Decisions

- **pi 拖拽与 Codex 同构**:把 `SortablePiProviderCard` 根容器从 `transition-all duration-300` 去掉(它给每帧 transform 套 300ms 阻尼,是粘滞感根因);拖拽激活约束、让位动画、手柄图标与 Codex 一致(ptr distance=8、GripVertical)。行为契约 = 079 批次 090 的「拖动即写盘」保持不变。
- **占位文案**:pi 提示词「当前文件不存在(显示为「无」)」→「文件不存在」;保留「保存后将在 … 创建该文件」的小字。三语同步。
- **pi 复制供应商**:弹 `ConfirmDialog`(「确定复制供应商「X」吗?副本将以「copy」结尾另存为新供应商。」,取消 / 确认);确认后**直接复制写盘**(key 冲突自动 `copy 2` 等),不开表单,成功 toast;保留 080「复制=新增追加到末尾」语义。
- **下拉菜单统一**:`Select`、`DropdownMenu`、`Popover` 的选项样式统一为 codex ModelInputWithFetch 那套(hover 灰底、间距字面对齐),所有触发器与选项 hover `cursor-pointer`。不物理重写 Select 组件。
- **「获取模型列表」统一弹窗**(`ModelSelectDialog`):
  - 标题「选择模型」;顶部**搜索框**按模型 ID 过滤(**大小写不敏感**),右侧 `X` 清除;列表子母序(**大小写敏感** — `glm-5.2` 与 `GLM-5.2` 是不同项)。
  - **claude/codex(及所有共享入口):单选** — 选中即回填「模型名称」并**直接关闭**,底部**无**取消/确定。
  - **pi:复选** — 勾选显示**序号**(1、2、3 …=勾选顺序,确定后按序号顺序加入列表),底部保留「取消」「确定」。
  - 适用点:Claude / Codex(含 Codex OAuth 模型列表)/ Gemini / Hermes / OpenClaw / OpenCode / Claude Desktop 的「获取模型列表」入口;pi 的「获取模型列表」。一个组件,入参 `mode: "single" | "multi"`。

## Out of scope

- pi 主卡/会话/其他表单区块、上游 presets/catalog、「思考档位」逐档映射、「模型测试」按钮。
- 不改物理 `Select` 组件(不换 DropdownMenu),不调整无关视图(技能页、会话页)。
- 不新增触发器或模式;原「全部/单个 获取模型列表」语义只替换为打开的弹窗,不新增行为。

## Testing strategy

- **拖拽**:detachfrom-fact 断言容器 class 不再含 `transition-all duration-300`(「无粘滞感」的直接代表),保持 090 的「拖动即写盘」用例;PiCard 拖拽布局快照不变。
- **提示词文案**:组件级断言占位显示「文件不存在」,以及 i18nParity 三语键值相同。
- **pi 复制**:取消不动、确认后调用 `addProvider(X copy)` / toast、不开表单的组件测试;080 的「new key 追加」契约保留。
- **下拉统一**:样式断言 hover 灰底 + `cursor-pointer` 出现在 SelectItem、DropdownMenuItem、Popover 触发器/项;键盘导航不回归(现有 Select/Radix 测试)。
- **ModelSelectDialog**:单选 = 点一项回填并关闭(断言底部无按钮);pi 复选 = 勾选显示序号 1..N 且确定按序号加入;搜索大小写不敏感、X 清除;排序**大小写敏感**(断言 `GLM-5.2` 与 `glm-5.2` 都出现且不合并);i18n parity。
- 收口跑完整前端 + Rust 门,然后刷新交付。