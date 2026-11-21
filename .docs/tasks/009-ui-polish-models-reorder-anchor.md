# 009-ui-polish-models-reorder-anchor.md

Status: anchor

## Problem

本轮收束 pi 供应链、设置页诊断、表单一致性与官方模型目录事实四处：models.json 供应商对象把 models 推到末尾便于手编；设置-通用存在 i18n 漏翻与拖拽导致页面弹跳的交互伤；表单「备注/API 请求地址/pi 标识」在 claude/codex/pi 三家之间不一致；qwen 官方发布模型原生上下文 262144，而 pi 画像目录沿用 1M 兑底。

## Decisions

- models.json 保存时把每个供应商对象的 `models` 键重排到对象末尾，其余相对序保持；读侧忽略序。原子写回通道不变。
- 设置-通用补齐 zh/en/ja 缺失键：settings.trayMenuOnLeftClick*；settings.editorToast.diskRefresh*；settings.newProviderCommonConfig.*；apps.pi（功能不动，仅文案钦定）。
- 拖拽弹跳：AppVisibilitySettings 拖拽句柄移到按钮左上独立 GripVertical 把手；非把手区不再启动拖拽；拖拽期间给页面滚动容器加净手锁（overscroll/pointer-events 策略）。
- 表单统一：① 删除 BasicFormFields 的「备注」输入块（Provider.notes 字段、Zod、后端 struct、迁移清存量键、i18n `provider.notes*` 三语随删——claude-desktop/universal 表单路径已另有入口，不动）；② CodexFormFields「API 请求地址」改为「base url」，Claude 侧同步归小写；③ pi 表单删 preview 图标块、`pi.form.key` 更名为 `供应商名称`、base url 接「管理与测速」指纹框。
- qwen 画像：pi-model-profiles.md qwen3.8 行 contextWindow `-` → 262144（maxTokens 保持 `-` 兑131072）；通用兑底 1M 不变。
- 完成后按常驻法则重建安装包刷新 app/installer。

## Out of scope

- 任何 harness 配置格式扩展性更动（models 次序不改变语义，仅排列）。
- qwen 以外的画像目录新增/修订（本次仅 qwen3.8 事实更正）。
- Provider.notes 若被上游其他动线（同步/导出）依赖，迁移清存量时先核依赖再清理（实现期核实）。
- apps 命名空间其他键名整理。

## Testing strategy

- Rust：pi_models 保存后 providers 对象键序 models 末尾的夹具测试；qwen3.8 画像断言 262144 单测（解析器测试守护格式）。
- 前端 vitest：AppVisibilitySettings 拖拽把手存在性 + 非把手区域点击不启动拖拽；表单 i18n key 落点（pi.form.name 渲染为「供应商名称」、codex label 为 base url）。
- 门禁：tsc / prettier / vitest / cargo fmt/clippy/test 全绿。
