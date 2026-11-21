# 119-about-page-pi-table-to-subpage.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

关于页移除“pi 模型默认填入表”的长表格正文显示；改为一个「查看 pi 模型默认填入表」按钮，点击后跳转到独立子页面展示原表格（关于本页 reinstatement 整洁）。

## Acceptance criteria
- [x] 关于页正文不出现表格；“查看 pi 模型默认填入表”按钮已添加。
- [x] 点击按钮打开子页面并呈现表格，返回操作同样复用 FullScreenPanel。
- [x] vitest：关于页测试继续通过，子页面渲染表格关键行。

