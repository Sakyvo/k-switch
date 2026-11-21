Status: done

## Parent

`.docs/tasks/013-provider-form-and-brand-polish-anchor.md`

## What to build

补齐 pageAnimations 的运行时门控，使主页进入设置、设置 Tab 切换、FullScreenPanel、供应商子页和列表入场等 Framer Motion 过渡在关闭时即时完成；保留 animate-spin/pulse 等加载反馈和 hover 色彩过渡。

## Acceptance criteria

- [x] pageAnimations=false 时切换设置“通用/路由”等 Tab 不产生位移或淡入动画。
- [x] pageAnimations=false 时页面、全屏子页和列表入场的 Framer Motion transition 为即时状态。
- [x] 加载类动画仍播放，transition-colors hover 仍保留。
- [x] 组件/集成测试覆盖设置 Tab 与至少一个全屏或列表动画路径。

## Blocked by

None - can start immediately
