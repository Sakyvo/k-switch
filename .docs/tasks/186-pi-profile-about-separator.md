Status: done

## Parent

`.docs/tasks/184-pi-profile-default-row-and-alphabetical-order-anchor.md`

## What to build

在 About 子页的「pi 模型默认填入表」里，把通用设置行与其余条目用一条更明显的分隔线区分开：首个数据行渲染更强的下边框，其余行沿用现有分隔样式。只改界面表现，不改数据文件、不新增 i18n 键。

## Acceptance criteria

- [x] 首个数据行（通用设置）下方出现一条比其余行更粗/更深的分隔线；其余行样式不变。
- [x] 加载中与加载失败时沿用既有空态，不渲染多余分隔结构。
- [x] 补一条回归测试覆盖“首行带分隔样式”（`tests/components/AboutSection.test.tsx` 渲染断言）。
- [x] `npx tsc --noEmit`、`pnpm format:check`、`npx vitest run` 全绿。

## 验证记录（2026-11-19）

- 先写失败断言（首行 `class` 不含 `border-b-2`）→ 实现后转绿。
- `npx vitest run`：153 文件 / 825 测试通过（含新增用例）。
- `npx tsc --noEmit` 无输出；`pnpm format:check` 全部通过。
- release 构建的前端产物（`.target/web/assets/index-*.js`，14:37）包含 `border-b-2`，确认改动进入交付。

## Blocked by

- None - can start immediately