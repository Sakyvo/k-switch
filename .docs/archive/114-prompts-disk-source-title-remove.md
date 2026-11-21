# 114-prompts-disk-source-title-remove.md

Status: done

## Parent

`.docs/tasks/011-ui-polish-batch-anchor.md`

## What to build

提示词管理移除「磁盘上配置所在的来源」堆头（for example `<h3>prompts.diskSourceTitle</h3>`），直接把磁盘路径以副行形式显示（跟随正文提示）。

## Acceptance criteria
- [x] prompts diskSourceTitle 标题从 UI 拔除；路径信息仍以正文副行显示。
- [x] i18n 键 diskSourceTitle 清理（zh/en/ja 同步）。
- [x] vitest：断言标题缺失且路径文本可看到。

