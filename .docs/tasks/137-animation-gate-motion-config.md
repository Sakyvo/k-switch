Status: done

## Goal

让「动画」开关在关闭时真正盖住 Framer Motion，使全屏子页、对话框、下拉、toast、列表入场与页面切换全部即时呈现。

## Context

`src/index.css` 的 `html.animations-off` 规则只能压 CSS animation/transition；`FullScreenPanel` 使用 `motion.div` 的 opacity 0→1（`duration: 0.2`），`App.tsx` 页面切换同样使用 Framer Motion，因此关闭动画后仍可见淡入。

## Requirements

- `src/hooks/usePageAnimationsGate.ts` 在关闭时设置 `MotionGlobalConfig.skipAnimations = true`，开启时恢复 `false`，卸载时复位。
- 覆盖范围：全屏子页、对话框、下拉、toast、列表入场、页面切换。
- 保留：`animate-spin`、`animate-pulse` 等加载反馈动画，以及 `transition-colors` hover 变色。

## Acceptance

- 关闭动画后从主页进入供应商编辑无淡入，设置页 Tab 切换即时。
- 开启动画后行为恢复；加载类动画在两种状态下均正常播放。
