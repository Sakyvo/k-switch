Status: done

## Parent

`.docs/tasks/012-kaiserreich-brand-and-polish-anchor.md`

## What to build

动画开关（`pageAnimations`，默认启用）的管理范围扩大到页面切换的全部进场/过渡动画：关闭时 FullScreenPanel 子页淡入、对话框、下拉菜单、toast、列表入场、头部过渡（如窗口控制切换的 duration-300）等全部即时呈现。保留两类例外：(1) 按钮 hover 的色彩淡入（transition-colors 全类）不受开关影响；(2) 加载类指示（animate-spin 旋转、animate-pulse 骨架屏等功能反馈）永远播放不看开关。机制上取全局门控的最小侵入实现（如按开关注入抑制动画的根级规则），确保新增动画组件默认也被覆盖。

## Acceptance criteria

- [x] 关闭动画后：进设置页/子页（FullScreenPanel）、开关对话框、下拉菜单等均无渐变，直接呈现
- [x] 开启动画后全部过渡照常（回归）
- [x] 按钮 hover 色彩淡入在两种状态下都保留
- [x] 加载指示（spin/pulse）在关闭动画时仍正常旋转/脉动
- [x] 前端检查绿（含新增门控行为测试）

## Blocked by

None - can start immediately
