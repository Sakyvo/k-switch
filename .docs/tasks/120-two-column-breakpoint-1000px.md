Status: done

## Parent

`.docs/tasks/012-kaiserreich-brand-and-polish-anchor.md`

## What to build

修正双列排布断点：默认窗口 1030px 下表单/设置页稳定双列。把四处 `xl:grid-cols-2`（供应商表单字段区、设置页高级区、pi 供应商表单两处）改为 `min-[1000px]:grid-cols-2` 任意值断点，不动全局 tailwind 配置。效果：默认窗口（扣滚动条 ~1015px）双列；最小窗口 940px 单列。

## Acceptance criteria

- [x] 四处断点全部改为 `min-[1000px]:grid-cols-2`，全库无残留的表单/设置双列 `xl:grid-cols-2`
- [x] 视口 ≥1000px 时对应区域两列，<1000px 单列（测试断言 class 字符串与响应式行为）
- [x] `pnpm typecheck`、相关 vitest 全绿

## Blocked by

None - can start immediately
