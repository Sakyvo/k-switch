# 095-mcp-paste-smart-import.md

Status: done

## Parent

`007-mcp-row-ops-and-ui-polish-anchor.md`

## What to build

新增 MCP 表单的 JSON 配置框升级为官方示例一键导入（仅 JSON 模式，TOML 模式不动）：

- `{"mcpServers": {"名字": {...}}}` 自动解包，标题取自键名 —— 修复当前 parseSmartMcpJson 把 `mcpServers` 误当服务器名、把内层整个映射误当配置的静默错误。
- 既有形态保持：单键包装 `{"名字": {...}}`、裸 spec 对象、`"名字": {...}` 键值片段。
- command 为整行字符串时（tavily / Cursor 风格 `"npx -y mcp-remote https://…"`）按空白拆分为 command + args，尊重简单引号。
- 仅含 `url` 而无 command 的对象按远程 http 服务器接受（现有校验要求 http/sse 必须有 url，不再要求显式 type）。
- `mcpServers` 内含多个服务器时弹确认（检测到 N 个，将导入全部），确认后逐个建档并按表单当前勾选的应用启用，不进入单服务器编辑态。
- Windows 裸 `npx` 不自动改写为 `cmd /c`，用户内容所见即所得。
- `mcp.error.singleServerObjectRequired` 不再作为 mcpServers 包装的报错；三语文案随语义调整同步。

## Acceptance criteria

- [x] tavily 官方示例原样粘贴 → 表单正确填出标题 `tavily-remote-mcp` 与拆分后的 command/args，无报错
- [x] mcpServers 单服务器与多服务器分别走解包与「全部导入」确认路径
- [x] url-only 粘贴按 http 通过校验；command 缺 url 缺的 stdio 仍报错
- [x] vitest 覆盖解析矩阵与多服务器确认流转；三语 key 无残留旧义

## Blocked by

None - can start immediately
