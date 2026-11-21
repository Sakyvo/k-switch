# 117-drag-scroll-lock-edge.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

主页面「应用显示」拖拽 chip 期间，正确锁定最近的可滚动祖先容器 scrollTop，防止移动至窗口边缘时整个窗口自动滑动；释放或取消后恢复。

## Acceptance criteria
- [x] 主页面应用显示拖拽时窗口边缘接近不产生 scrollTop 变化。
- [x] 松开或取消拖拽后 scrollTop 恢复。
- [x] vitest：模拟拖拽开始/结束，断言 scrollTop 锁定与恢复逻辑被调用。

