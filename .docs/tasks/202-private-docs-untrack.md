Status: done

## Parent

`.docs/tasks/199-release-v1-readme-anchor.md`

## What to build

把只应留在本地的项目说明从 Git 索引中移除，并防止后续误提交：`AGENTS.md`、`CONTEXT.md` 用 `git rm --cached` 从索引移除，本地工作副本保持原样；`CLAUDE.md` 继续忽略；三个文件都写入 `.gitignore`。这一步会留下“从仓库删除”的暂存变更，这是预期结果，因为公开仓库不应包含这些文件。

不要删除本地文件，不要改写这些文件的内容，不要把它们的修改混入发布文案。

## Acceptance criteria

- [ ] `git ls-files AGENTS.md CONTEXT.md CLAUDE.md` 不再列出任何文件。
- [ ] `AGENTS.md` 与 `CONTEXT.md` 的本地工作副本仍存在，内容未被本卡改写。
- [ ] `.gitignore` 显式包含 `AGENTS.md`、`CONTEXT.md`、`CLAUDE.md` 三个条目，且没有把 `.docs/` 整体误忽略。
- [ ] `git status --short` 中这三个文件不会以可提交的新增/修改形式出现；索引移除的删除记录保留为预期变更。
- [ ] 不 commit、不 push、不配置 remote。

## Blocked by

None - can start immediately
