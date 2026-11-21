Status: done

## Parent

`.docs/tasks/004-pi-batch3-cleanup-anchor.md`

## What to build

**pi 表单 / 详情页观感扫尾包**,五项合一(均为“所见即所得”微改,合并为了不产生无价值 PR):

1. **移除顶部「models.json 已被外部修改」提示条** 与 **底部「刷新」按钮**:watcher 静默刷新保留,不再打扰用户。
2. **模型行测试按钮图标** `TestTube` → `TestTubeDiagonal`。
3. **展开区左列对齐**:「支持图片输入」与「最大输出 Token 数」输入框与左列(支持扩展思考 / 上下文)X 坐标对齐——把右列容器的左侧 padding/offset 拉齐,两列用文字左对齐基线。
4. **隐藏数字输入原地 spinner**(`appearance: none`-ish),手输体验不变。
5. **「重置模型设置」语义更新**:点击后输入框**显示**默认生效值 1048576 / 131072(仅显示,不落盘);保存时若用户点击保留/保存把 value 写入 models.json;不点保存关闭不写入。思考档位保持 `Pi 默认` 占位。

## Acceptance criteria

- [ ] 顶部横幅移除 + 底部刷新按钮移除(刷新语义保留由 watcher 实现)
- [ ] 测试按钮图标为 45° 倾斜版本
- [ ] 展开区左右两列在是 X 坐标基线上对齐
- [ ] 数字输入无步进按钮(Keyboard 手输保留)
- [ ] 重置后字段显示 1048576 / 131072;不保存不落盘;保存后写入同样值(不为空键)
- [ ] 前端检查全绿

## Blocked by

- None - can start immediately
