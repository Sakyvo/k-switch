Status: done

## Parent

`.docs/tasks/012-kaiserreich-brand-and-polish-anchor.md`

## What to build

Claude/Codex/Gemini 三家供应商表单的三个配置段（供应商路由配置/通用配置/有效配置）从内联大块编辑器压缩为整行入口按钮（标题 + chevron，与关于页「查看 pi 模型默认填入表」入口行同风格），放在原位置。点击进入各自 FullScreenPanel 子页，子页内复用现有编辑器 UI 不重写。「通用配置档案」行（直接保存通道）保持独立不动。

子页脏检语义：编辑器内容 vs 磁盘文件（复用提示词管理的 `content !== diskContent` 判定）；新建供应商无磁盘基准时回退为进入子页时的快照对比；有效配置子页只读、不做脏检；关闭时有未应用改动弹「放弃未保存的更改？」，放弃 = 还原进入时内容；表单级保存仍由表单保存按钮统一提交。

## Acceptance criteria

- [x] 三家表单不再内联渲染配置编辑器，改为三条入口行按钮；「通用配置档案」行不变
- [x] 每段入口打开 FullScreenPanel 子页，内容与原编辑器等价（复用组件）
- [x] 编辑器内容与磁盘不一致时关闭子页触发放弃确认；放弃后内容还原；一致时直接关闭
- [x] 新建供应商场景走快照对比；有效配置子页无脏检
- [x] 前端检查全绿（tsc、prettier、vitest 含新增行为测试）

## Blocked by

None - can start immediately
