Status: done

## Parent

`.docs/tasks/199-release-v1-readme-anchor.md`

## What to build

把 `.github/workflows/release.yml` 从上游遗留的“预发布 + 中文旧文案”改成 K-Switch 1.0.0 的正式发布入口：Release 标题使用 `K-Switch v1.0.0`，取消固定的 `prerelease: true`，正文英文在前、中文在后，内容与 README 的定位一致。正文应包含 fork 披露、核心定位（只做切换与本地配置文件管理）、下载矩阵和上游归属，不复制整份 CHANGELOG。

保持构建矩阵、签名逻辑和产物命名不变；本卡只改发布元信息与文案，不触发构建。

## Acceptance criteria

- [ ] `release.yml` 中不再有 `prerelease: true`，正式发布路径为 `prerelease: false` 或等价设置。
- [ ] Release 标题为 `K-Switch v1.0.0`（或使用 `github.ref_name` 得到同一结果），与 tag `v1.0.0` 一致。
- [ ] Release 正文英文在前、中文在后，包含：第三方 fork 披露、`K-Switch like the Kaiserreich.`、只做 switch / 本地配置文件唯一真相的定位、macOS/Windows/Linux 下载矩阵、非官方 CC Switch 声明。
- [ ] 正文不写成长 changelog，不出现 `ccswitch.io`，不把未验证的签名/公证状态写成既成事实。
- [ ] `package.json`、`src-tauri/tauri.conf.json` 与 Release 文案中的版本号一致，均为 `1.0.0`。
- [ ] 工作流 YAML 可解析；构建矩阵与签名相关步骤未被本卡改动。
- [ ] 不添加 remote、不 commit、不 push、不打 tag。

## Blocked by

- `200-readme-en-zh-and-assets.md`
