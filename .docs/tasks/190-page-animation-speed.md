Status: done

## Parent

`.docs/tasks/188-animation-speed-and-app-label-anchor.md`

## What to build

给「页面动画」加一个速度倍率：设置项持久化到设备级 `settings.json`，三处被门控的 UI 过渡按 `基准 ÷ (1.5 × 倍率)` 缩放；开关左侧出现齿轮按钮（仅在动画开启时可见），点开 Popover 可输入两位小数或用预设，`0.00` 与开关双向同步。术语与文案见 `CONTEXT.md`「动画速度倍率」。

## Acceptance criteria

- [x] `pageAnimationSpeed` 贯穿 `src/types.ts`、`useSettingsForm` 归一化、Rust `AppSettings`（字段 + 默认值 + 缺省反序列化），缺失/非法值回落 `1.00`，统一两位小数。
- [x] 三处过渡时长按 `基础时长 ÷ (1.5 × 倍率)` 生效；`pageAnimations === false` 或倍率为 `0.00` 时取 `0`。
- [x] 归一化纯函数单测覆盖：缺失、`0`、`0.33`、`1.00`、`10.00`、超界、NaN、多位小数。
- [x] 齿轮按钮位于动画开关左侧，仅在开关开启时可见；Popover 含数字输入（步进 0.01）与预设 `0.33 / 0.75 / 1.00 / 1.50 / 0.00`、「恢复默认」；不使用滑块。
- [x] 倍率调到 `0.00` 时开关自动显示为关；重新打开开关恢复上次非零倍率（首次 `1.00`）。
- [x] 中/英/日新增 `settings.pageAnimationSpeed`、`settings.pageAnimationSpeedHint`、`settings.pageAnimationSpeedReset`（含 0.00 等于关闭、1.00 为基准的说明）。
- [x] 交互与缩放行为的回归测试覆盖上述要点。
- [x] 前端检查（typecheck / format / vitest）与后端检查（fmt / clippy / cargo test）全绿。

## 验证记录（2026-11-20）

- 先红后绿：`tests/lib/animationSpeed.test.ts`（17 条，归一化与 `基准 ÷ (1.5 × 倍率)` 语义）、`tests/components/PageAnimationSpeed.test.tsx`（7 条，齿轮可见性/预设/两位小数输入/0.00 联动/恢复上次倍率）。
- 归一化接缝：`src/lib/animationSpeed.ts` 提供 `normalizePageAnimationSpeed` 与 `pageTransitionDuration`；`useSettingsForm` 在加载与重置两处归一化，Rust `AppSettings.page_animation_speed` 缺失回落 1.0（新测试 `page_animation_speed_defaults_and_round_trips`）。
- 三处时长统一走该辅助函数：页面切换（0.13）、设置页（0.2）、全屏面板（0.3，经 `transitionDuration` 透传）。
- 三语文案新增 `pageAnimationSpeed` / `pageAnimationSpeedHint` / `pageAnimationSpeedValue` / `pageAnimationSpeedReset`。
- 回归：`AnimationGateTabs`、`SettingsAnimationSwitch` 两处源码断言改为校验统一门控，行为等价。
- 验证：前端 157 文件 / 858 测试通过、`tsc --noEmit` 无错、`pnpm format:check` 通过；后端 `cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test --features test-hooks` 全绿（测试进程加 `NO_PROXY=127.0.0.1,localhost` 隔离系统代理注入）。

## Blocked by

- None - can start immediately