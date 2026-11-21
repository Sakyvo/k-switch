# 062-pi-list-cards-align-to-main-style.md

Status: review

## Parent

`.docs/tasks/000-ui-align-and-usage-removal-anchor.md`。

## What to build

pi 页列表视觉统一——现有 pi 卡片是我临时写的 `rounded-xl border p-4` 散件，与主页卡片不一致：

- 卡片容器、密度、字号、行距与主页卡片同款（按 061 对齐后的主页基准调）；
- pi 卡片右侧的 `编辑` / `删除` 按钮从文字按钮改为图标按钮，与主页语义一致；
- 拖拽句柄样式与主页一致；
- 保留 pi 特有语法的变体：内置继承型徽章仍按 ADR 0008 规则显示、pi 无 `使用中` 标记；
- **模型元数据徽章从列表卡片移除**（上下文长度/图像输入等按 Q7 决策去子页显示）。

## Acceptance criteria

- [x] pi 列表卡片与主页卡片视觉完全一致（圆角/间距/字号/按钮样式），除 pi 特有内容（内置继承徽章、无启用开关）外无差异；
- [x] 编辑/删除为图标按钮，且与主页同款按钮组件/样式；
- [x] 列表卡片上不再显示模型上下文长度或图像输入徽章；
- [x] pi 页的读写语义零变化（仍走 055 的 watch 层，磁盘取代逻辑不变）；
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（卡片样式断言或快照更新）。
- [x] 完成后刷新 `.target` 交付，更新 `delivery.json`，验收包追加 062 条目。

## Blocked by

- `061-main-provider-card-density-and-badge-align.md`（复用它对齐后的主页卡片规范）
