# 103-window-animation-and-settings-entry.md

Status: done

## Parent

`.docs/tasks/010-window-settings-pi-contract-anchor.md`

## What to build

扩大默认窗口纵向空间，并在通用设置增加默认启用的页面过渡动画开关：关闭时页面进入/退出即时显示，开启时现有页面过渡加速约 1.5 倍但不影响 hover。扩大设置入口交互区域，使左上角 K Switch 品牌区域与齿轮都进入设置。

## Acceptance criteria

- [x] 默认窗口高度与合理最小高度增加，现有小屏布局不溢出
- [x] 动画设置三语可见、默认启用并持久化
- [x] 开关只影响页面切换/进入退出过渡，不改变 hover 等局部动画
- [x] 启用时过渡速度约为当前 1.5 倍，禁用时即时呈现
- [x] 点击左上角 K Switch 品牌区域进入设置
- [x] vitest 覆盖默认值、切换持久化和入口点击

## Blocked by

None - can start immediately
