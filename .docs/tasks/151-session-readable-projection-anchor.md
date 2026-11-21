Status: anchor

## Problem

会话管理当前把 pi、Codex、Claude 等 provider 的包装文本、注入内容、图片占位和工具结果直接显示为普通消息，导致标题和正文难以阅读。需要在保留 K Switch 当前会话管理布局的前提下，精选移植上游 4.x 的可读性处理。

## Decisions

- 后端 Rust 统一产出标题与详情共用的会话可读投影。
- 首条标题必须是真人用户提示词；包装/注入消息不得污染标题。
- 注入内容默认隐藏，由当前会话开关控制并记忆；工具调用与结果合并为可折叠执行步骤。
- 支持安全 Markdown、Codex 图片可读显示和 Claude 命令事件。
- 左栏显示项目文件夹名；右栏打开文件夹必须只打开、不创建目录，并保留复制路径。
- 保留当前左右分栏、气泡、目录和列表布局；不整体移植上游 reader。
- 长期架构取舍见 `.docs/adr/0014-session-readable-projection-with-current-layout.md`；行为边界见 `.docs/spec/session-readability.md`。

## Out of scope

- 整体移植上游 4.x reader 页面和视觉主题。
- 会话云同步、摘要生成、全文索引和新的 provider。
- 远程图片自动加载、网页内嵌预览和目录创建。

## Testing strategy

- Rust provider 解析、标题抽取、注入识别、工具步骤、图片投影和异常输入测试。
- React 渲染、Markdown 安全边界、开关、标题与文件夹交互测试。
- Tauri 只读打开文件夹命令测试。
- 通过项目规定的前端检查、后端检查和最小产品验收。
