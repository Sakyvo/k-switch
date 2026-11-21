# 077-hide-skills-everywhere.md

Status: done

## Parent

`002-pi-polish-and-sessions-anchor.md`

## What to build

按用户要求把所有 harness 的 Skills 管理入口暂时屏蔽（"读盘太麻烦，日后重写"语义）:

- 工具栏主栏的 Skills/扳手图标按钮不再渲染（所有应用类型，包括 pi、claude、codex 等全部）。
- 「/skills」「/skills-discovery」视图的路由不再可达：主中不再渲染它们；若路由状态点意外落入，也改跳 providers。
- 后端命令与 Skills 数据模型、同步/分发链、其余设置入口不动。仅隐藏 UI；日后重写时复还原。
- 与 Skills 有关的其它外围入口(欢迎页、首次安装提示之类）也同步隐藏。
- 保留一个源代码注释："skills 管理本批全局隐藏；重写后放开"。

## Acceptance criteria

- [ ] 任何当前应用下工具栏都不再出现 Skills 按钮；直接通过 `currentView` 用字典进入"视图"也无效（消化回 providers)
- [ ] 现有 skills 相关命令/资料路径不动； pi 页面不受影响
- [ ] AppSwitcher 与其它四键仍正常； vitest 断言覆盖
- [ ] 其它 features 门户绿地

## Blocked by

None - can start immediately
