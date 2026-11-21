Status: done

## Parent

`.docs/tasks/004-pi-batch3-cleanup-anchor.md`

## What to build

**修复两处「点击按钮不弹弹窗、应用卡死」**。

现象:pi 卡片「删除模型」(删除确认)与「获取模型列表」按钮,点击后页面冻结——不出现弹窗,不响应任何点击,需强退。

排查方向(优先对齐):检查有无渲染循环(如 Dialog content 冒泡到 useEffect)、焦点锁冲突(Dialog + 父组件按住焦点)、事件透传到已卸载组件、或 Radix Dialog 与自定义 json-editor 双重焦点管理互斥。修复骨架姿势:如果根因与 071 的「编辑假死」是同宗,一并结案(届时把 071 从 review 转 done)。

修复维持 078 已定的删除确认弹窗语义——不要顺带砍掉确认。

## Acceptance criteria

- [ ] 点「删除模型」:确认弹窗立即可见、交互;点「删除」完成删除;点「取消」弹窗消失不卡住
- [ ] 点「获取模型列表」:弹窗立即可见、可交互;失败后点击仍可操作;不复现卡死
- [ ] 若根因与 071 编辑假死同宗,`071` 由 review 转 done
- [ ] 前端检查全绿,不新增依赖

## Blocked by

- None - can start immediately
