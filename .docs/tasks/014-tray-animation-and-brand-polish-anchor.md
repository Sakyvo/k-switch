Status: anchor

## Problem

批次 013 后仍有五类用户可见缺陷：托盘「快速显示」开关语义因双重取反而整体反了（开启时左键无反应、关闭时左键开窗）；黑白红品牌在控件层未收口（主按钮蓝、Tab 高亮蓝、开关绿、新增按钮橙仍存）；动画开关压不住 Framer Motion，关闭后仍能看到子页与页面切换的淡入；pi 供应商表单两列表头基线不齐；Claude/Codex 的 base url 与 API Key 因提示框只挂单列而底部不齐。

## Decisions

- 托盘事件判定统一用原始偏好值（开启＝快速显示＝左键开主窗），`show_menu_on_left_click` 用取反后的菜单态；补四种组合语义测试。
- 设计令牌层收口：`button.tsx` 主按钮改 `bg-primary text-primary-foreground`、`tabs.tsx` 激活态改 `bg-primary`、`switch.tsx` 选中态改 `bg-primary`。保留健康/在线/接管状态绿、`destructive` 红、URL 链接蓝。
- 「+」浮动按钮由橙改 Kaiser 红，保留圆形与阴影结构。
- 动画开关接入 `MotionGlobalConfig.skipAnimations`，覆盖全屏子页、对话框、下拉、toast、列表入场与页面切换；保留 `animate-spin`、`animate-pulse`、`transition-colors`。
- pi 表单两列表头纳入同一 grid row、统一行高，模型列表仍独立增长。
- Claude/Codex 的 base url 提示框移出单列、作为横跨整行的提示条，固定黑底白字。

## Out of scope

- 不改健康/在线/接管状态绿、`destructive` 危险红、URL 链接蓝。
- 不改托盘右键菜单内容与 Linux 平台约束。
- 不逐个组件改 className，只走设计令牌收口。
- 不用固定高度强制动态模型列表与左列全等高。

## Testing strategy

- 每张切片先补最小 RED，再实现；托盘与动画开关补语义级测试，布局补齐断言结构性对齐。
- 前端门禁 typecheck + Prettier + Vitest；涉及 Rust 时跑 fmt + clippy + cargo test。
- 批次收尾重建 NSIS 安装包，原子刷新 app/installer delivery，并运行 verify.ps1。
