Status: done

## Parent

`.docs/tasks/192-pi-profile-catalog-remote-source-anchor.md`

## What to build

建起远端上游仓库并让它拒收坏表：公开仓库 `Sakyvo/k-switch-data`，首版内容与当前种子逐字一致，仓库侧加一个零依赖校验脚本与 GitHub Actions。

- 仓库结构：`catalog/pi-model-profiles.md`、`README.md`（说明用途、格式与推送约定）、`LICENSE`（与项目一致）、`.github/workflows/validate.yml`、`scripts/validate.mjs`。
- 首版目录 = 当前 `src-tauri/pi-model-profiles.md` 内容，仅补 spec 规定的注释头。
- 校验脚本实现 spec 的六条规则；CI 在 push 与 PR 上运行，失败即红。
- 提交信息约定 `catalog: <一句话>`；不打 tag，不维护 CHANGELOG。

## Acceptance criteria

- [x] 仓库公开可访问（`https://github.com/Sakyvo/k-switch-data`），`main` 上 `catalog/pi-model-profiles.md` 与种子逐字一致；raw 稳定 HTTP 200，jsDelivr 首次 200、后续间歇超时（见验证记录）。
- [x] 校验脚本对合法文件通过（30 条），对坏数据报错（实测 `grok-4.5` 改 `500000` → 退出码 1）。
- [x] CI 在合法 push 上 success（run 44730313034），在故意改坏 `main` 的一行上 failure（run 44730784561），随后 revert（run 44730911273 success），临时分支 `ci-negative-check` 已删除。
- [x] README 写明用途、格式、校验规则与推送约定，并指向项目内契约。
- [x] 建库与推送按用户原始要求执行；仓库内只有目录、校验脚本、README 与 MIT LICENSE，不含任何 K Switch 源码或私有数据。
## 验证记录（2026-11-20）

- `gh repo create Sakyvo/k-switch-data --public --source=. --push`；CI workflow `validate catalog` 9 秒内完成。
- 负向验证在 `main` 上做了一次并立即 revert（保留在历史里，供审计）。
- 通道实测（2026-11-20）：`raw.githubusercontent.com` 稳定 200（0.56s）；`cdn.jsdelivr.net` 先 200、数分钟后超时（30s 无响应），属该网络对 jsDelivr 的间歇不可达。回退通道按尽力而为处理，不影响主通道，也由内置种子兜底。

## Blocked by

- None - can start immediately
