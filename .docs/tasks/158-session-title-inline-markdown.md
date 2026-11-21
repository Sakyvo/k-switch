Status: done

## Parent

`.docs/tasks/156-session-ui-polish-anchor.md`

## What to build

为标题类短文本提供行内 Markdown 出口：清洗块级标记（`#` 标题符、`>` 引用符、列表符、``` 围栏、`---` 分隔线、行首缩进），渲染粗体、斜体与行内码；链接只取文字，不在 2 行 clamp 的列表项里产生可点击元素；清洗后再叠加现有 `highlightText` 搜索高亮。左栏会话项标题、右栏详情头部标题、右侧「对话目录」预览三处共用该出口。

## Acceptance criteria

- [x] 左栏标题不再显示 `**`、`----`、围栏等标记。
- [x] 右栏详情头部标题与左栏标题使用同一实现（`renderInlineMarkdown`）。
- [x] 右侧目录预览同样走该出口，不再显示原始标记。
- [x] 搜索时标题内仍能高亮命中，且高亮与行内样式共存。
- [x] 链接只渲染文字，不产生 `<a>`。
- [x] 列表卡片高度与 `line-clamp-2` 不变；未引入 Markdown 渲染库。
- [x] 三个出口与清洗规则有 React 测试（`SessionTitleInline.test.tsx` 10 项、`SessionTitleExits.test.tsx` 3 项）。

## Blocked by

None - can start immediately
