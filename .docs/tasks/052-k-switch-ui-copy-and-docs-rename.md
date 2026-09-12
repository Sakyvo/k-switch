# 052-k-switch-ui-copy-and-docs-rename.md

Status: review

## Parent

`.docs/prd/2026-09-07-rename-to-k-switch.md`（决议见 `.docs/adr/0007-rename-to-k-switch.md`）

## What to build

把用户可见文案层面全部更名为 K Switch：

1. **三语 i18n**：`zh`/`en`/`ja` 三份 locale 中全部用户可见的 `CC Switch Lite` 换成 `K Switch`（各约 20 处，含 app.title、skillStorage、WebDAV 默认根显示串、配置目录提示、attribution 等）；不改动 key 结构，不换语言表达习惯。
2. **前端硬编码清理**：`ClaudeDesktopProviderForm` 与 `useProviderActions` 中两处中文硬编码文案同步更名。
3. **README 三语**：此前为原封的上游营销版（标题仍是 CC Switch、含上游赞助区块），替换为精简的 K Switch 三语 README（定位、特性、开发命令），保留上游 MIT 归属说明。
4. **docs/user-manual 三语**：3 份 prompts 手册页机械更名。
5. **deplink.html**：开发用深链测试页标题与链接 scheme 改为 `k-switch://`。
6. **不回溯历史**：`.docs/archive/`、`.docs/handoffs/`（历史批次记录部分）、既有 issue、旧 PRD 与历史 ADR 内容保持原样。
7. 三语 locale 断言在 `tests/config/liteIdentity.test.ts` 同步（app.title=K Switch、`k-switch-sync`、`~/.k-switch/...` 等）。

## Acceptance criteria

- [x] `grep -rn "CC Switch Lite\|cc-switch-lite\|ccswitch-lite" src/ tests/` 为空（仅 README 系列中刻意的"前身为/formerly CC Switch Lite"追溯句保留）。
- [x] `docs/user-manual` 三语中产品名不再出现 CC Switch Lite。
- [x] i18n key 结构未变，三语各文件解析正常；`tests/config/liteIdentity.test.ts` 的 locale 断言与新文案一致。
- [x] 上游归属语句原义保留（README 显著注明基于上游 CC Switch 3.15.0、非官方）。
- [x] 历史文档目录未被改动（git diff 仅限上述范围）。
- [x] 前端全绿：`tsc --noEmit` / `prettier --check` / `vitest run`（414/414）。
- [x] 后端不动代码，门禁保持绿（`cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 31 套件于 051 更名后重验全绿）。
- [x] 重建 NSIS 并刷新 `.target` 交付，`delivery.json` 指纹更新（见验收包），验收包追加 052 条目。

## Implementation notes（实施记录）

- README 三语从"上游原封版"重写为精简项目自述；上游赞助/营销区块不迁移到 K Switch 门面（符合 002 utilitarian 报表边界）。
- locale 里 `webdavSync.remoteRootDefault` 这类"显示给用户的默认值文本"随真实默认值（k-switch-sync）同步。
- 供应商预设中的 `utm_content=ccswitch` 属合作方归因参数，非软件身份，保留。

## Blocked by

- `050-k-switch-identity-constants-and-dir-relocation.md`
