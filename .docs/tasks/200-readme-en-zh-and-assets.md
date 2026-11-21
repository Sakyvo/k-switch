Status: done

## Parent

`.docs/tasks/199-release-v1-readme-anchor.md`

## What to build

把面向发布的两份 README 写成同一套定位的英文版与中文版：英文为默认入口，中文从顶部手动跳转；删除日文版。首屏必须让第一次访问的人明白 K-Switch 只做切换与配置文件管理，并明确它是 CC Switch 的第三方精简 fork。正文突出“直接写工具原本读取的本地配置文件，不创建第三方 sidecar 配置树”，同时用 `Also included` 保留上游原生能力的存在感但不抢主线。

加入用户提供的当前界面截图作为唯一 README 截图，替换掉旧版蓝色 CC Switch 截图；截图中的测试数据按用户要求原样保留。下载区只指向 Releases，不硬编码未经构建验证的签名声明，也不链接仍属上游的 `docs/user-manual/*`。

## Acceptance criteria

- [ ] `README.md` 为英文默认版，顶部有 `简体中文` 跳转到 `README_ZH.md`；`README_ZH.md` 顶部有 `English` 跳回。
- [ ] `README_JA.md` 已删除，仓库中不再有日文 README 入口。
- [ ] 首屏包含 logo、`# K-Switch`、`K-Switch like the Kaiserreich.`，英文副标题 `Only the switch. Your config files stay yours.`，中文副标题 `只做切换，管好配置文件。`；中文版保留英文口号原句。
- [ ] hero 下方有第三方 fork 披露，明确“CC Switch 的第三方 fork 精简版 / 解决上游部分臃肿问题 / 非官方 CC Switch”，并保留上游 MIT 归属链接。
- [ ] 正文明确“直接读写本地配置文件；不创建 per-provider sidecar 文件；不制造 shadow config tree”，且没有把应用自身数据库说成不存在。
- [ ] 有支持矩阵，至少覆盖 Claude Code、Codex、Gemini CLI、OpenCode、OpenClaw、Hermes、Claude Desktop、pi；不把未验证的平台写成已支持。
- [ ] 有下载区、三步上手、`Also included`（代理/MCP/Skills/Prompts/Sessions/pi 等上游能力简要列出）、FAQ、License。
- [ ] README 不出现 `docs/user-manual/*` 链接，不出现 `ccswitch.io`，不点名 magpie。
- [ ] 用户提供的截图已加入 `assets/screenshots/` 并在两份 README 中引用；旧 CC Switch 截图已删除或不再被引用。
- [ ] 所有相对链接都能在仓库内解析；Markdown 结构在 GitHub 渲染下无断裂标题层级。

## Blocked by

None - can start immediately
