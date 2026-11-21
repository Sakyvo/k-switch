# K Switch ｜ 人工验收包（pi 请求头模板 177–180）

生成时间：2026-11-11 ｜ 构建入口：`CARGO_BUILD_JOBS=1 npx tauri build --ignore-version-mismatches --bundles nsis`

## 一、交付物（已刷新，2026-11-11 13:28）

| 项 | 值 |
| --- | --- |
| 版本 | 1.0.0 |
| 可执行文件 | `.target/.distribution/app/k-switch.exe`（28,630,016 B，SHA-256 `df889d821d060a9a2f9c6b6b030150c888ec2fbb7584bd4c49da923b0bb74473`） |
| 安装包 | `.target/.distribution/installer/K Switch_1.0.0_x64-setup.exe`（9,221,596 B，SHA-256 `67d3743f286fad80ac7481787b59aeb79ebc5199a921b5fb7ee311ee9260fab7`） |
| 来源指纹 | `8daf41e54e32cac355e17f96cb50413e993b2a3e66cb560bd724b8cd975915c7` |
| 交付状态 | `pending-manual-acceptance`（待人工验收） |
| 聚合快捷方式 | `K:\Projects\distribution\k-switch.lnk` → `.target\.distribution` |

启动方式：直接运行 `.target/.distribution/app/k-switch.exe`，或用安装包安装后从开始菜单启动。

`scripts/verify.ps1` 全部通过：delivery schemaVersion、app/installer 哈希与大小、源码指纹、聚合快捷方式、无遗留旧输出根、`.target` 已忽略、无旧身份字符串残留。

## 二、本批内容（177–180）

- **177 内置模板填入**：pi 供应商表单请求头区「添加」左侧新增「一键写入 ▾」，内置 `Claude Code`（6 项）与 `Codex`（5 项）；整组替换、非空且不同时二次确认；只改表单草稿，保存供应商才落盘。
- **178 自定义模板库**：管理模板弹窗支持新建/编辑/重命名/删除/复制内置/从当前另存、整段 `Key: Value` 粘贴解析；模板存 K Switch 数据目录，跨供应商复用，应用为一次性复制不追溯。
- **179 测试与拉取接通**：模型测试与模型列表拉取都使用当前未保存的草稿请求头；模型级头按大小写不敏感覆盖供应商同名头；自定义头替换内置默认头且不重复发送。
- **180 集成与发布**：完整链路后台证据 + release 构建 + 交付刷新 + 本验收包。

契约：`.docs/spec/pi-header-templates.md`。术语：`CONTEXT.md`「Pi 请求头模板」。

## 三、已验证（passed）

| 项 | 结果 |
| --- | --- |
| 前端测试（全量） | **151 文件 / 802 项通过** |
| 前端测试（本轮定向复跑） | 21 文件 / 128 项通过（含 `nsisInstaller`、i18n 对齐与键覆盖、全部 pi 组件测试） |
| 前端类型检查 | `tsc --noEmit` 无错误 |
| 前端格式 | `prettier --check` 通过 |
| 后端格式 | `cargo fmt --check` 通过 |
| 后端静态检查 | `cargo clippy --features test-hooks -- -D warnings` 退出码 0 |
| 后端库测试 | `cargo test --features test-hooks --lib`：共 1249 项，多轮运行均为 1249 通过；其中 `pi_prompts` 符号链接 1 项在本机偶发失败（环境性，见第四节） |
| 后端集成测试 | 30 个测试二进制全部通过（4 批，退出码均 0）：app_config_load / app_type_parse / codex_model_catalog / common_config_templates / common_config_validation / deeplink_import / hermes_roundtrip / import_export_sync / lite_identity / mcp_commands / provider_commands / provider_service / proxy_commands / disk_deletion / disk_distribution / effective_files / global_prompts / instanceless_integration / layered_config / layered_config_claude_gemini / layered_migration / local_route_overlay / mcp_discovery / mcp_disk_row_ops / official_migration / skill_discovery / skill_retarget / skill_sync / strict_synchronization / support |
| 请求头专项 | `stream_check` 42 通过（含「供应商头覆盖内置默认值且不重复发送」「无自定义头时保持内置头」）；`model_fetch` 23 通过；`pi_header_templates` 10 通过 |
| 前端构建 | `vite build` → `.target/web/`（2665 模块） |
| release 构建 | 成功：`k-switch.exe` 28,630,016 B + NSIS 安装包 9,221,596 B |
| 交付刷新 | `delivery.ps1 -Kind app` / `-Kind installer` 均成功，指纹 `8daf41e5…` |
| 交付校验 | `scripts/verify.ps1` → `All checks passed` |

## 四、未验证（unverified-environment / skipped-manual）

| 项 | 分类 | 说明 |
| --- | --- | --- |
| （原「后端集成测试二进制」项已转为 passed） | — | 见第三节「后端集成测试」 |
| `pi_prompts::tests::writes_through_a_symlink_without_replacing_it` | `unverified-environment` | 本机 Windows 拒绝遍历该卷重解析点：`Os { code: 44, "无法遍历路径，因为它包含不受信任的装入点." }`。该文件不属本批且未纳入版本控制 |
| 界面交互全流程（1–14） | `skipped-manual` | 需人工按第五节执行 |
| Claude Code 模板对目标中转站的实际接受性 | `skipped-manual` | 需真实站点验证；后台仅做本地请求捕获，不计为实站通过 |
| Codex 模板对「千刀」以外中转站 | `skipped-manual` | 无凭据、不主动发请求 |

## 五、待人工验收清单

前置：安装或运行本版应用，进入 pi 页 → 添加一个测试供应商（不要用真实付费中转站）。

| # | 操作 | 预期 |
| --- | --- | --- |
| 1 | 请求头区「添加」左侧是否有 `一键写入 ▾` | 存在且与相邻按钮同族样式；下拉含 `Claude Code`、`Codex`、管理模板入口 |
| 2 | 键盘 Tab 到「一键写入」→ Enter 展开 → 方向键 → Enter | 全程可键盘完成，焦点可见 |
| 3 | 空请求头时选 `Codex` | 直接填入 5 行，不弹确认 |
| 4 | 已有不同请求头时选 `Claude Code` | 弹「将替换当前全部请求头」；取消后草稿不变 |
| 5 | 确认替换 | 整组替换为 6 行 Claude Code 头，无两套客户端标识混杂 |
| 6 | 填入后逐行改头名与值 | 不丢焦点、不整行跳走；改成与另一行同名时明确报错 |
| 7 | 点「保存供应商」 | 写入 `~/.pi/agent/models.json`；重开该供应商可见实际值 |
| 8 | 管理模板 → 新建 → 粘贴整段 `Key: Value` | 按首个冒号切分、忽略空行与 `#` 注释；结果显示为行 |
| 9 | 粘贴含 `Authorization` / `!cmd` / `{{x}}` 并保存 | 明确报错并指出行号，**不回显敏感值**，模板库不新增 |
| 10 | 保存模板后关闭应用重开 | 模板仍在；可在另一供应商菜单直接选用 |
| 11 | 删除/重命名该模板 | 已应用该模板的供应商草稿与磁盘值**不受影响** |
| 12 | 表单内「测试」与「获取模型列表」 | 使用当前未保存请求头；同名头只出现一次 |
| 13 | 长头名/长值输入 | 不撑破布局、不横向溢出 |
| 14 | 中文/英文/日文切换 | 模板相关文案与插值完整，无缺失键 |

## 六、本批次引入的工程变更（需知悉）

1. **`src-tauri/nsis/installer.nsi`**：新增 `!include LogicLib.nsh` 与 `!include "Win\RestartManager.nsh"`。原因：项目自定义模板停留在 2.8 时代，而 Tauri CLI 2.12.4 的 `utils.nsh` 依赖 `${If}` 与 `RestartManager_*` 宏，缺引用导致 makensis 报 `macro named "RestartManager_StartSession" not found`。补引用后打包成功，`tests/config/nsisInstaller.test.ts` 仍通过。
2. **依赖安装方式**：本机 Windows 拒绝遍历 `K:` 卷上所有重解析点（符号链接与 junction 皆然，最小复现：自建符号链接创建成功但读取报「不受信任的装入点」），pnpm 的 `.pnpm` 符号链接布局完全不可用。本次改用 `npm install` 安装（真实目录、重解析点 0），临时生成的 `package-lock.json` 已删除以避免污染 pnpm 仓库，但 `node_modules` 中解析到的版本高于 `pnpm-lock.yaml`：`vite 7.3.8`（锁 7.3.0）、`autoprefixer 10.6.2`（锁 10.4.22）、`@tauri-apps/cli 2.12.4`（锁 2.8.1，而 Rust 侧 `tauri` 解析为 2.10.3）。**这是一次性环境绕行，非项目依赖策略变更**；恢复 pnpm 可用后应复原锁文件版本并重跑交付校验。
3. **构建入口调用方式**：因 `build.beforeBuildCommand` 为 `pnpm run build:renderer`，本次以 `-c '{"build":{"beforeBuildCommand":""}}'` 覆盖并在之前单独执行 `npm run build:renderer`，产物仍写入契约规定的 `.target/web/`。

## 七、已知限制

- Claude Code 内置模板六项为公开资料核对后的**精简候选**（`User-Agent: claude-cli/2.1.319`、`x-app: cli`、`anthropic-version: 2023-06-01`、`anthropic-beta: claude-code-20250219`、`Accept`、`Content-Type`），未经目标中转站实测。
- Codex 内置模板五项**原样采用**已验证成功的「千刀」配置，不代表其他中转站可用。
- 模板为静态非认证请求头，不含会话/轮次动态字段；等价于一次性副本而非运行时伪装插件。
- 内置模板随发布维护，不自动联网升级，不读取本机 CLI 版本。

## 八、失败时应重开的卡片

| 现象 | 重开 |
| --- | --- |
| 菜单缺失、位置错误、键盘不可用 | 177 |
| 替换确认/取消语义错误、草稿与落盘不一致 | 177 |
| 模板增删改、跨供应商复用、判重或非法头校验出错 | 178 |
| 测试或拉取未带草稿请求头、同名头重复 | 179 |
| 文案缺失、语言切换异常 | 177 / 178（按界面归属） |
| 构建产物无法启动或安装包异常 | 180 |

## 九、后续（非阻塞）

1. 恢复 pnpm 可用后复原锁文件依赖版本，重跑构建与 `scripts/verify.ps1`。
2. 用户完成第五节人工验收后，将 177–180 由 `review` 置 `done` 并归档批次。