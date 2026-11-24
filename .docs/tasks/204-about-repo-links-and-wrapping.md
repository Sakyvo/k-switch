Status: done

## Parent

None（独立 UI 修正，无批次锚点）

## What to build

关于页顶部按钮叫「上游仓库」却指向 `farion1231/cc-switch`，与「K Switch 自己的仓库」语义相反；同时归属区把一整句版权声明塞进 13rem 标签列，挤成三行，值又右对齐，读起来散。

- 顶部按钮改为本仓库入口 `https://github.com/Sakyvo/k-switch`，文案新键 `settings.aboutLite.projectRepository`；原上游链接下移到归属列表，并做成可点击行。
- 归属列表改成「短标签 + 长值」：`版权` 承载原长句（移至 `copyrightNotice`），新增 `原始版权` 行，标签列收窄到 `8rem`，所有值左对齐、自然换行。
- 文案本体（长版权句、`attributionHint`、`summary`）一字不改，只调整键名与渲染位置。

## Acceptance criteria

- [x] 顶部按钮按 `settings.aboutLite.projectRepository` 可查到，点击打开 `https://github.com/Sakyvo/k-switch`。
- [x] 归属区「上游仓库」行渲染为按钮，可访问名为 URL，点击打开 `https://github.com/farion1231/cc-switch`。
- [x] 版权行标签是短词 `settings.aboutLite.copyright`，长句在值区（`settings.aboutLite.copyrightNotice`）且 `break-words`、无 `sm:text-right`。
- [x] 新增「原始版权」行显示 `Copyright (c) 2025 Jason Young`。
- [x] 三语资源齐备：`projectRepository` / `copyright` / `copyrightNotice` / `originalCopyright` 在 zh、en、ja 均有值，键集仍完全一致。
- [x] `liteIdentity` 白名单随键名改为 `settings.aboutLite.copyrightNotice`，产品名口径未放开。
- [x] `npx tsc --noEmit`、`pnpm format:check`、`npx vitest run` 全绿。
- [x] release 构建并刷新 `.target/.distribution/app/` 与 `.target/.distribution/installer/`。

## 验证记录（2026-11-24）

- 先改断言（顶部按钮名 `projectRepository`、上游行按 URL 取按钮、版权行 DT/DD 结构与 `break-words`）→ 实现后转绿。
- 全量前端门：`npx vitest run` = 158 文件 / 863 测试通过；`npx tsc --noEmit` 无输出；`pnpm format:check` 全部通过。
- 三语键集由 `i18nParity.test.ts` 的「本批新增与改名的键」覆盖（`projectRepository` / `copyright` / `copyrightNotice` / `originalCopyright`），`liteIdentity.test.ts` 白名单改指 `copyrightNotice`，仍约束「CC Switch」只出现在归属文案里。
- 真实中文资源渲染核对（临时 jsdom 用例，验完即删）：顶部按钮文案 `K Switch 仓库` + `title`/目标 `https://github.com/Sakyvo/k-switch`；归属四行为 `许可证→MIT License`、`版权→© farion1231 与 CC Switch 贡献者（MIT）；K Switch 分支在此基础上继续开发`（`break-words`、左对齐）、`原始版权→Copyright (c) 2025 Jason Young`、`上游仓库→` 可点击 `BUTTON`（可访问名为 URL）。
- release 构建：`CARGO_BUILD_JOBS=1 npx tauri build --ignore-version-mismatches --bundles nsis` 产出 `.target/cargo/release/k-switch.exe`（28,708,864 B）与 `K Switch_1.0.0_x64-setup.exe`（9,222,466 B）；首次尝试因可用内存不足在 LLVM 段 OOM，清理残留 `rustc` 后重跑通过。产物内含新前端资源指纹 `index-BFEHN0ap` 与 `Sakyvo/k-switch` 字符串。
- 交付刷新：`delivery.ps1 -Kind app` / `-Kind installer`，两者 source fingerprint `661b5fc2…`，状态 `pending-manual-acceptance`。

## Blocked by

- None - can start immediately