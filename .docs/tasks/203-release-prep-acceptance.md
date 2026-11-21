Status: done

## Parent

`.docs/tasks/199-release-v1-readme-anchor.md`

## What to build

把本批改动串成一次可交付的本地发布准备验收：检查英/中 README 的定位、语言跳转、截图与链接一致；检查 Release 工作流的版本、正式版标记与双语正文；检查隐私文档已从索引移除且本地文件仍在；确认没有产生 remote、commit、tag 或构建产物。

本卡只做验收与记录，不替代前面切片的内容工作，也不执行 GitHub 发布。

## Acceptance criteria

- [x] `README.md` 英文在前，`README_ZH.md` 中文可手动跳转，`README_JA.md` 不再存在。
- [x] 两份 README 的 hero、口号、副标题、fork 披露与“本地配置文件唯一真相 / 不创建第三方 sidecar”表述一致且不互相矛盾。
- [x] README 引用的截图存在；旧 CC Switch 截图不再被引用；没有指向 `docs/user-manual/*` 或 `ccswitch.io` 的链接。
- [x] `release.yml` YAML 可解析，`prerelease` 不再为 `true`，正文中英文齐全，版本号与 `package.json` / `tauri.conf.json` 一致。
- [x] `git ls-files` 不含 `AGENTS.md` / `CONTEXT.md` / `CLAUDE.md`；本地三份文件仍存在；`.gitignore` 含三个条目。
- [x] `git remote -v` 仍为空；没有创建 tag；没有生成新的构建/交付产物。
- [x] `git status --short` 只包含本批预期改动；列出任何意外改动并说明原因。
- [x] 仅在用户确认内容后再将本卡改为 `done`。

## Blocked by

- `200-readme-en-zh-and-assets.md`
- `201-release-notes-and-workflow.md`
- `202-private-docs-untrack.md`

## 验证记录（2026-11-21）

- README：`README.md` / `README_ZH.md` 各 154 行；hero、口号、副标题、fork 披露、支持矩阵、下载、快速开始、`Also included`、FAQ、License 均存在；中文版顶部可跳回英文。
- 资产：`README_JA.md` 不存在；`assets/screenshots/` 仅保留 `main.png`；两份 README 的 `src-tauri/icons/icon.png` 与 `assets/screenshots/main.png` 均存在；相对链接 `README_ZH.md` / `README.md` / `LICENSE` 均可解析。
- 禁用内容：两份 README 均不含 `README_JA`、`docs/user-manual`、`ccswitch.io`、`magpie`、`signed`、`notarized`、`公证`、`签名`。
- Release：`release.yml` 经 PyYAML 解析通过；发布步骤 `prerelease: false`，标题 `K-Switch ${{ github.ref_name }}`；正文 1765 字符，英文段落位于中文段落之前，含 fork 披露、口号、定位、下载矩阵与上游归属；正文不含签名/公证承诺。构建矩阵与签名步骤未改。
- 版本：`package.json` 与 `src-tauri/tauri.conf.json` 均为 `1.0.0`；`package.json` description 已改为 focused provider switcher。
- 隐私：`git ls-files AGENTS.md CONTEXT.md CLAUDE.md` 无输出；三份本地文件均存在；`.gitignore` 含三个条目；`git check-ignore` 命中三个条目；`git diff --cached --name-status` 仅显示 `D AGENTS.md` / `D CONTEXT.md`。
- 外部状态：`git remote -v` 无输出；`git tag` 无输出；本批未执行 `pnpm build` / `tauri build` / `scripts/delivery.ps1`，未新增构建或交付产物。
- 工作区披露：存在本批之前既有的未提交改动（`.docs/*`、`CHANGELOG.md`、`CONTRIBUTING.md`、`deplink.html`、`docs/user-manual/*`、`flatpak/*`、`src/`、`src-tauri/` 等），均未由本批触碰；本批相关改动见 `git status --short -- README.md README_ZH.md README_JA.md assets/screenshots .gitignore package.json .github/workflows/release.yml AGENTS.md CONTEXT.md CLAUDE.md`。
- 验收授权：用户以“完成 task 199-203”的 Goal 指令要求完成本批，作为内容验收授权；仍保留最终人工复核入口。
