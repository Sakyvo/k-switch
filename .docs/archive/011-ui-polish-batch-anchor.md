# 011-ui-polish-batch-anchor.md

Status: anchor

## Problem

本批收敛 13 组 UI/交互摩擦：窗口默认尺寸不足、供应商子页面携带卡纸包裹、表单/设置在超大视宽下未利用双列、pi 管理与测速缺预选、Claude/Codex 表单三段架构占位过多、动画开关未盖入设置进出场与 Tab 切换、拖拽 chip 诱发窗口滚动、磁盘提示条风格与文案不统一、pi 配置档案 i18n 缺钥匙直出、编辑图标不统一、关于页宽表占主位置、窗口拖拽滚动。

## Decisions

- 窗口默认 1030×780（min 940×640），生效位：`tauri.conf.json`。
- 「够大双列」语义：**表单页 + 设置页** 在 ≥1280px 放为两列；供应商列表、提示词管理、关于页单列。
- Claude/Codex 表单三段架构（供应商路由配置/通用配置/有效配置）改为按钮行，点击后进各自 FullScreenPanel 子页面（MD）复用现有脏检退出。
- 动画开关（pageAnimations=false）盖住：主页→设置进出动画 + 设置页 Tab 切换动画。
- 拖拽期间锁定父容器 scrollTop，阻止拖到窗口边缘导致页面滑动；释放后恢复。
- 「检测到磁盘配置变更」提示条改为常温按钮行：「磁盘已更新，重新加载」/「稍后处理」。
- pi 管理与测速：打开时把当前供应商 `baseUrl` 推到候选候选列表第一位（复刻 `buildInitialEntries` 语义）。
- pi 卡片与表单编辑图标统一为 Edit2（带方盒画笔）。
- 提示词管理移除 `prompts.diskSourceTitle` 堆头，直接路径行。
- 一次性补齐 commonConfigProfiles 命名空间 zh/en/ja；并扫 actor-code 里其他展示位 i18n 缺钥匙一并补齐。
- 关于页 pi 填入表折叠为一条按钮，点击后单独子页面展示。

## Out of scope

- 提示词管理与关于页的双列布局（按 Q4=B 除外）。
- 供应商列表改双列（明确除外）。
- 重建安装包的指纹继承与人工验收工作流（沿用既有）。
- syn 1.0.109 构建补丁的撤销（待杀软根因解除）。

## Testing strategy

- 前端 vitest：布局类断言（视宽双列类存在）、动画开关对 transition 的处理、拖拽锁定函数被调用、磁盘提示条按钮、pi 测速选中当前 baseUrl 为首选。
- 前端 i18n parity 校验：`commonConfigProfiles` 与已有租户组 zh/en/ja 键数量对称。
- 后端不涉及 schema 变更，沿用 fmt/clippy/test（test-hooks）。
- 验收门槛照旧：`pnpm exec tsc --noEmit` + `format:check` + `test:unit` 与后端 fmt/clippy/test 全绿；按常驻法则重建安装包并刷新 `.target/.distribution/`。
