# 106-settings-directory-and-drag-scroll.md

Status: done

## Parent

`.docs/tasks/010-window-settings-pi-contract-anchor.md`

## What to build

按指定顺序重排高级设置；配置文件目录仅显示实际存在的本地 harness（含 pi），每行只保留 folder 打开和 copy 复制路径图标，删除浏览目录/恢复默认及其他编辑能力；主页面显示恢复整体 chip 拖拽，并在拖拽期间锁定页面滚动防止上下边缘自动滚动。

## Acceptance criteria

- [x] 高级页顺序严格为模型测试配置、配置文件目录、数据管理、备份与恢复、云同步、日志管理
- [x] 模型测试默认值为 claude-opus-5.5、gpt-6-astra@low、gemini-3.8-flash-preview
- [x] 目录列表仅显示实际存在目录，pi 不存在时不显示
- [x] 每行仅有 folder 打开和 copy 复制，浏览/恢复默认/编辑入口消失
- [x] 主页面显示恢复整体 chip 拖拽，左侧把手不再单独启动拖拽
- [x] 拖拽至窗口上下边缘不改变页面 scrollTop，拖拽结束恢复滚动
- [x] vitest 覆盖目录过滤、按钮动作和拖拽滚动锁

## Blocked by

None - can start immediately
