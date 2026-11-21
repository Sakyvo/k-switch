# 113-form-segments-collapse-to-buttons.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

Claude/Codex 表单的三个大区（供应商路由配置/通用配置/有效配置）各压缩为单按钮；点击进入对应 FullScreenPanel 子页面（行内编辑移除），脏检查与原“放弃修改”通道一致。

## Acceptance criteria
- [x] 表单正文不再内嵌三段配置编辑器；新增三个按钮行对应导航。
- [x] 点击按钮进入子页面，编辑后保存/取消返回表单（复用现有 dirty-check 退出确认）。
- [x] vitest：断言按钮存在、调用 onNavigate 到对应子页面；且表单容器的 segments 类不再直接编译。

