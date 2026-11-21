Status: done

## Parent

`.docs/tasks/160-session-toc-jump-perf-anchor.md`

## What to build

修正 Claude 供应商表单模型映射表的「1M」表头与下方勾选框列错位：表头网格去掉 `px-1`（表头相对行内容系统性右偏 4px 的来源），并把第 4 个表头单元格居中，与行内 `justify-center` 的勾选框对齐。「模型角色」表头保持原样。

## Acceptance criteria

- [x] 表头网格与行网格的列起点一致（表头不再有 `px-1`、行不再有对应缩进）。
- [x] 「1M」表头文字中心与下方勾选框中心对齐。
- [x] 其余三个表头（模型角色、显示名称、实际请求模型）与其列内容的相对位置不发生意外变化。
- [x] `line-clamp`／布局高度不受影响；不新增依赖。
- [x] 前端 `tsc --noEmit`、`prettier --check` 与相关测试通过。

## Blocked by

None - can start immediately
