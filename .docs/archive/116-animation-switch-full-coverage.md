# 116-animation-switch-full-coverage.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

动画设置（转场动画）显式盖住「主页 → 设置」的进入动画与设置页 Tab 切换动画；已经覆盖的表单/设カード动画不受影响。

## Acceptance criteria
- [x] pageAnimations=false 时：进入设置页 slide 动画与 Tabs 内容 fade 动画的 duration 为 0，直接切换。
- [x] 切换设置页 tab 回到正常动画启用时仍旧生效（视觉回归）。
- [x] vitest：对 leaf transition 属性在 pageAnimations=false 下断言为 `0s` / 「none」。

