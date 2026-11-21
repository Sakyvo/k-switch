Status: anchor

## Problem

会话管理页有三个可用性缺陷：过滤菜单手写清单漏掉 pi 与 hermes（后端与类型都已支持，仅菜单项缺失）；左栏标题、右栏标题和右侧目录预览直接显示 Markdown 原文，`**`、`----`、围栏等标记原样露出；右栏消息区因全局隐藏滚动条而失去可视滚动条，长会话只能靠滚轮。

## Decisions

- 过滤菜单从 `APP_ORDER` 派生并排除 `claude-desktop`，消除手写清单这个漏项根因。
- 标题类短文本走行内 Markdown 出口：清洗块级标记，渲染粗体/斜体/行内码，链接只取文字，并与搜索高亮叠加。
- 三个出口（左栏标题、右栏详情标题、右侧目录预览）共用同一实现。
- 右栏消息区恢复常显细滚动条，`.scrollbar-thin` 提取到 `index.css`，同时消除 `DeepLinkImportDialog` 的内联重复。
- 不改左栏 Radix `ScrollArea`，不引入 Markdown 渲染库，不改列表卡片高度与 clamp 行数。

## Out of scope

- 左栏滚动实现与虚拟化逻辑。
- 会话列表卡片高度、clamp 行数、气泡样式。
- 新增 Markdown 渲染依赖。

## Testing strategy

- 菜单派生结果的单元测试：含 pi 与 hermes、不含 claude-desktop、顺序与 `APP_ORDER` 一致。
- 标题行内渲染测试：块级标记被清洗、行内样式生效、搜索高亮仍命中、非法链接不产生可点击元素。
- 三个出口共用同一函数的回归测试。
- 滚动条类存在于 `index.css` 且被右栏容器引用；前端检查全绿。
