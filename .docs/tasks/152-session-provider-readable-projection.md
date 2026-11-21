Status: done

## Parent

`.docs/tasks/151-session-readable-projection-anchor.md`

## What to build

为会话 provider 建立统一的可读投影：识别并清理 pi Skill、Claude 本地命令与注入文本、Codex 图片占位和环境上下文；从首条真实用户提示词生成标题；将 developer/system 注入标记为注入内容；将 pi 工具调用与结果配对为可折叠执行步骤；为 Codex 图片保留可安全读取的图片引用与 caption。保持旧格式无法结构化时的兼容降级。

## Acceptance criteria

- [x] 标题、摘要和详情使用一致的真人内容清理规则（`session_manager/readable.rs`，pi/codex/claude 标题抽取均调用 `human_text`）。
- [x] 纯包装/注入消息不成为标题；没有真人提示词时按规格兜底（`image_only_message_does_not_become_a_title`、`image_placeholder_is_not_human_text_and_title_skips_it`）。
- [x] pi `toolCall`/`toolResult`、Claude 命令/注入、Codex 图片均有 provider 测试（`load_messages_pairs_tool_calls_with_results`、`slash_command_becomes_a_command_block_not_user_text`、`tool_use_and_result_pair_into_readable_blocks`、`image_placeholder_becomes_an_image_block_with_local_path` 等）。
- [x] 损坏 JSONL、缺失图片、未配对工具结果不会中断会话扫描或读取（`parse_session_file_survives_broken_lines`、`unpaired_tool_result_does_not_break_loading`）。
- [x] 不记录或回显敏感图片数据和凭据（`image_data_is_never_inlined_into_blocks`；图块只保留路径与媒体类型）。

## Blocked by

None - can start immediately
