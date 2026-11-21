Status: done

## Parent

`.docs/tasks/188-animation-speed-and-app-label-anchor.md`

## What to build

修正设置页「主页面显示」里 pi 显示成原始 key `apps.pi` 的缺陷：三份语言资源补齐该键，并用一条回归测试锁住“界面不出现原始 i18n key”这一契约。

## Acceptance criteria

- [x] zh/en/ja 的 `apps` 段均新增 `"pi": "pi"`，应用可见性里 pi 的标签渲染为 `pi`。
- [x] 新增回归测试：渲染应用可见性组件后，所有标签都不以 `apps.` 开头（或等价断言：每个 `APP_META.nameKey` 在三种语言里都能解析）。
- [x] 既有应用顺序/可见性测试不退化。
- [x] `npx tsc --noEmit`、`pnpm format:check`、`npx vitest run` 全绿。

## 验证记录（2026-11-20）

- 先写失败测试 `tests/components/AppVisibilityLabels.test.tsx`（三语缺 `apps.pi` 时 4 条全红）。
- 补 `"pi": "pi"` 到 zh/en/ja 的 `apps` 段并导出 `APP_META` 后转绿（4/4）。
- `npx vitest run`：157 文件 / 858 测试通过；`npx tsc --noEmit` 无错；`pnpm format:check` 通过。

## Blocked by

- None - can start immediately