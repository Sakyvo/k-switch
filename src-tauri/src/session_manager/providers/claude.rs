use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::config::get_claude_config_dir;
use crate::session_manager::readable;
use crate::session_manager::{SessionBlock, SessionMessage, SessionMeta};

use super::utils::{
    extract_text, parse_timestamp_to_ms, path_basename, read_head_tail_lines, truncate_summary,
    TITLE_MAX_CHARS,
};

const PROVIDER_ID: &str = "claude";

pub fn scan_sessions() -> Vec<SessionMeta> {
    let root = get_claude_config_dir().join("projects");
    let mut files = Vec::new();
    collect_jsonl_files(&root, &mut files);

    let mut sessions = Vec::new();
    for path in files {
        if let Some(meta) = parse_session(&path) {
            sessions.push(meta);
        }
    }

    sessions
}

pub fn load_messages(path: &Path) -> Result<Vec<SessionMessage>, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open session file: {e}"))?;
    let reader = BufReader::new(file);
    let mut messages = Vec::new();

    for line in reader.lines() {
        let line = match line {
            Ok(value) => value,
            Err(_) => continue,
        };
        let value: Value = match serde_json::from_str(&line) {
            Ok(parsed) => parsed,
            Err(_) => continue,
        };

        if value.get("isMeta").and_then(Value::as_bool) == Some(true) {
            continue;
        }

        let ts = value.get("timestamp").and_then(parse_timestamp_to_ms);

        // 系统侧记录：local_command 输出、命令事件等
        if value.get("type").and_then(Value::as_str) == Some("system") {
            project_system_record(&value, ts, &mut messages);
            continue;
        }
        let message = match value.get("message") {
            Some(message) => message,
            None => continue,
        };

        let role = message
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string();

        if role == "assistant" {
            project_assistant_message(message, ts, &mut messages);
        } else {
            project_user_message(message, ts, &mut messages);
        }
    }

    Ok(messages)
}

/// `system/local_command` 记录：命令本体与输出合并成命令事件。
///
/// 真实记录里上一条 user 消息带着 `<command-name>`，本条只有 stdout；
/// 两者属于同一个命令事件，因此优先并回上一条命令块。
fn project_system_record(value: &Value, ts: Option<i64>, out: &mut Vec<SessionMessage>) {
    let raw = value
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let output = readable::local_command_output(raw);
    let command_label = value
        .get("commandRun")
        .and_then(|run| run.get("command"))
        .and_then(Value::as_str)
        .map(|command| {
            let args = value
                .get("commandRun")
                .and_then(|run| run.get("args"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            if args.is_empty() {
                format!("/{command}")
            } else {
                format!("/{command} {args}")
            }
        });

    // 并回紧邻的、还没有输出的命令事件
    if let Some(output) = output.as_deref() {
        if let Some(previous) = out.last_mut() {
            if let Some(SessionBlock::Command {
                label,
                output: slot,
            }) = previous
                .blocks
                .iter_mut()
                .find(|b| matches!(b, SessionBlock::Command { .. }))
            {
                if slot.is_none() {
                    *slot = Some(output.to_string());
                    previous.content = format!("{label}\n{output}");
                    return;
                }
            }
        }
    }

    let Some(label) = command_label.or_else(|| output.as_deref().map(|_| "/command".to_string()))
    else {
        if raw.trim().is_empty() {
            return;
        }
        out.push(SessionMessage {
            role: "system".to_string(),
            content: raw.trim().to_string(),
            ts,
            injected: true,
            ..Default::default()
        });
        return;
    };

    out.push(SessionMessage {
        role: "system".to_string(),
        content: match &output {
            Some(output) => format!("{label}\n{output}"),
            None => label.clone(),
        },
        ts,
        blocks: vec![SessionBlock::Command { label, output }],
        ..Default::default()
    });
}

/// 纯工具结果消息：不当作真人文本。
fn is_pure_tool_result(message: &Value) -> bool {
    match message.get("content") {
        Some(Value::Array(items)) => {
            !items.is_empty()
                && items
                    .iter()
                    .all(|item| item.get("type").and_then(Value::as_str) == Some("tool_result"))
        }
        _ => false,
    }
}

fn project_assistant_message(message: &Value, ts: Option<i64>, out: &mut Vec<SessionMessage>) {
    let mut blocks = Vec::new();
    let mut texts = Vec::new();

    if let Some(Value::Array(items)) = message.get("content") {
        for item in items {
            match item.get("type").and_then(Value::as_str).unwrap_or("") {
                "thinking" => {
                    if let Some(text) = item.get("thinking").and_then(Value::as_str) {
                        let text = text.trim();
                        if !text.is_empty() {
                            blocks.push(SessionBlock::Text {
                                text: format!("[thinking] {text}"),
                            });
                        }
                    }
                }
                "tool_use" => {
                    blocks.push(SessionBlock::ToolCall {
                        id: item
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        name: item
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("tool")
                            .to_string(),
                        target: tool_target(item.get("input")),
                    });
                }
                _ => {
                    if let Some(text) = item.get("text").and_then(Value::as_str) {
                        let text = text.trim();
                        if !text.is_empty() {
                            texts.push(text.to_string());
                            blocks.push(SessionBlock::Text {
                                text: text.to_string(),
                            });
                        }
                    }
                }
            }
        }
    } else if let Some(text) = message.get("content").and_then(Value::as_str) {
        let text = text.trim();
        if !text.is_empty() {
            texts.push(text.to_string());
            blocks.push(SessionBlock::Text {
                text: text.to_string(),
            });
        }
    }

    if blocks.is_empty() {
        return;
    }
    out.push(SessionMessage {
        role: "assistant".to_string(),
        content: texts.join("\n"),
        ts,
        blocks,
        ..Default::default()
    });
}

fn project_user_message(message: &Value, ts: Option<i64>, out: &mut Vec<SessionMessage>) {
    let mut blocks = Vec::new();
    let mut raw_text = String::new();
    let mut tool_results = Vec::new();

    if let Some(Value::Array(items)) = message.get("content") {
        for item in items {
            match item.get("type").and_then(Value::as_str).unwrap_or("") {
                "tool_result" => {
                    let text = item.get("content").map(extract_text).unwrap_or_default();
                    tool_results.push((
                        item.get("tool_use_id")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                        text,
                        item.get("is_error")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    ));
                }
                "image" => blocks.push(SessionBlock::Image {
                    path: None,
                    label: item
                        .get("source")
                        .and_then(|s| s.get("media_type"))
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    media_type: item
                        .get("source")
                        .and_then(|s| s.get("media_type"))
                        .and_then(Value::as_str)
                        .map(str::to_string),
                }),
                _ => {
                    if let Some(text) = item.get("text").and_then(Value::as_str) {
                        raw_text.push_str(text);
                    }
                }
            }
        }
    } else if let Some(text) = message.get("content").and_then(Value::as_str) {
        raw_text.push_str(text);
    }

    // 纯工具结果消息：保留为工具块，不当作真人文本
    if !tool_results.is_empty() && raw_text.trim().is_empty() {
        let call_id = tool_results[0].0.clone();
        blocks.insert(
            0,
            SessionBlock::ToolResult {
                call_id,
                name: None,
                text: tool_results
                    .iter()
                    .map(|(_, text, _)| text.clone())
                    .collect::<Vec<_>>()
                    .join("\n"),
                failed: tool_results.iter().any(|(_, _, failed)| *failed),
            },
        );
        out.push(SessionMessage {
            role: "tool".to_string(),
            content: String::new(),
            ts,
            blocks,
            ..Default::default()
        });
        return;
    }

    // 斜杠命令本身是命令事件，不是用户正文
    if let Some(label) = readable::slash_command(&raw_text) {
        out.push(SessionMessage {
            role: "system".to_string(),
            content: label.clone(),
            ts,
            blocks: vec![SessionBlock::Command {
                label,
                output: readable::local_command_output(&raw_text),
            }],
            ..Default::default()
        });
        return;
    }

    match readable::human_text(&raw_text) {
        Some(human) => {
            blocks.insert(
                0,
                SessionBlock::Text {
                    text: human.clone(),
                },
            );
            out.push(SessionMessage {
                role: "user".to_string(),
                content: human,
                ts,
                blocks,
                ..Default::default()
            });
        }
        None => {
            if !raw_text.trim().is_empty() {
                out.push(SessionMessage {
                    role: "user".to_string(),
                    content: raw_text.trim().to_string(),
                    ts,
                    injected: true,
                    blocks,
                });
            } else if !blocks.is_empty() {
                out.push(SessionMessage {
                    role: "user".to_string(),
                    content: "Image".to_string(),
                    ts,
                    blocks,
                    ..Default::default()
                });
            }
        }
    }
}

/// 工具调用的可读目标：命令 > 文件路径 > 描述。
fn tool_target(input: Option<&Value>) -> Option<String> {
    let input = input?;
    for key in ["command", "file_path", "path", "pattern", "description"] {
        if let Some(value) = input.get(key).and_then(Value::as_str) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub fn delete_session(_root: &Path, path: &Path, session_id: &str) -> Result<bool, String> {
    let meta = parse_session(path).ok_or_else(|| {
        format!(
            "Failed to parse Claude session metadata: {}",
            path.display()
        )
    })?;

    if meta.session_id != session_id {
        return Err(format!(
            "Claude session ID mismatch: expected {session_id}, found {}",
            meta.session_id
        ));
    }

    if let Some(stem) = path.file_stem() {
        let sibling = path.parent().unwrap_or_else(|| Path::new("")).join(stem);
        remove_path_if_exists(&sibling).map_err(|e| {
            format!(
                "Failed to delete Claude session sidecar {}: {e}",
                sibling.display()
            )
        })?;
    }

    std::fs::remove_file(path).map_err(|e| {
        format!(
            "Failed to delete Claude session file {}: {e}",
            path.display()
        )
    })?;

    Ok(true)
}

fn parse_session(path: &Path) -> Option<SessionMeta> {
    if is_agent_session(path) {
        return None;
    }

    let (head, tail) = read_head_tail_lines(path, 10, 30).ok()?;

    let mut session_id: Option<String> = None;
    let mut project_dir: Option<String> = None;
    let mut created_at: Option<i64> = None;
    let mut first_user_message: Option<String> = None;

    // Extract metadata and first user message from head lines
    for line in &head {
        let value: Value = match serde_json::from_str(line) {
            Ok(parsed) => parsed,
            Err(_) => continue,
        };
        if session_id.is_none() {
            session_id = value
                .get("sessionId")
                .and_then(Value::as_str)
                .map(|s| s.to_string());
        }
        if project_dir.is_none() {
            project_dir = value
                .get("cwd")
                .and_then(Value::as_str)
                .map(|s| s.to_string());
        }
        if created_at.is_none() {
            created_at = value.get("timestamp").and_then(parse_timestamp_to_ms);
        }
        // Extract first real user message as title candidate
        // 与详情共用同一套清理规则：纯包装/注入/命令/工具结果不当标题
        if first_user_message.is_none() {
            let is_user = value.get("type").and_then(Value::as_str) == Some("user")
                || value
                    .get("message")
                    .and_then(|m| m.get("role"))
                    .and_then(Value::as_str)
                    == Some("user");
            if is_user {
                if let Some(message) = value.get("message") {
                    if !is_pure_tool_result(message) {
                        let text = message.get("content").map(extract_text).unwrap_or_default();
                        if let Some(human) = readable::human_text(&text) {
                            first_user_message = Some(human);
                        }
                    }
                }
            }
        }
        if session_id.is_some()
            && project_dir.is_some()
            && created_at.is_some()
            && first_user_message.is_some()
        {
            break;
        }
    }

    // Extract last_active_at, summary, and custom-title from tail lines (reverse order)
    let mut last_active_at: Option<i64> = None;
    let mut summary: Option<String> = None;
    let mut custom_title: Option<String> = None;

    for line in tail.iter().rev() {
        let value: Value = match serde_json::from_str(line) {
            Ok(parsed) => parsed,
            Err(_) => continue,
        };
        if last_active_at.is_none() {
            last_active_at = value.get("timestamp").and_then(parse_timestamp_to_ms);
        }
        // Look for custom-title entry (take the last one, i.e. first in reverse)
        if custom_title.is_none()
            && value.get("type").and_then(Value::as_str) == Some("custom-title")
        {
            custom_title = value
                .get("customTitle")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
        if summary.is_none() {
            if value.get("isMeta").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            if let Some(message) = value.get("message") {
                let text = message.get("content").map(extract_text).unwrap_or_default();
                if !text.trim().is_empty() {
                    summary = Some(text);
                }
            }
        }
        if last_active_at.is_some() && summary.is_some() && custom_title.is_some() {
            break;
        }
    }

    let session_id = session_id.or_else(|| infer_session_id_from_filename(path));
    let session_id = session_id?;

    // Title priority: custom-title > first user message > directory basename
    let title = custom_title
        .map(|t| truncate_summary(&t, TITLE_MAX_CHARS))
        .or_else(|| first_user_message.map(|t| truncate_summary(&t, TITLE_MAX_CHARS)))
        .or_else(|| {
            project_dir
                .as_deref()
                .and_then(path_basename)
                .map(|v| v.to_string())
        });

    let summary = summary.map(|text| truncate_summary(&text, 160));

    Some(SessionMeta {
        provider_id: PROVIDER_ID.to_string(),
        session_id: session_id.clone(),
        title,
        summary,
        project_dir,
        created_at,
        last_active_at,
        source_path: Some(path.to_string_lossy().to_string()),
        resume_command: Some(format!("claude --resume {session_id}")),
    })
}

fn is_agent_session(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.starts_with("agent-"))
        .unwrap_or(false)
}

fn infer_session_id_from_filename(path: &Path) -> Option<String> {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .map(|stem| stem.to_string())
}

fn collect_jsonl_files(root: &Path, files: &mut Vec<PathBuf>) {
    if !root.exists() {
        return;
    }

    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_jsonl_files(&path, files);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("jsonl") {
            files.push(path);
        }
    }
}

fn remove_path_if_exists(path: &Path) -> std::io::Result<()> {
    match std::fs::metadata(path) {
        Ok(meta) => {
            if meta.is_dir() {
                std::fs::remove_dir_all(path)
            } else {
                std::fs::remove_file(path)
            }
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn slash_command_becomes_a_command_block_not_user_text() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("s.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"message\":{\"role\":\"user\",\"content\":\"<command-message>effort</command-message><command-name>/effort</command-name><command-args>high</command-args>\"},\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
                "{\"type\":\"system\",\"subtype\":\"local_command\",\"content\":\"<local-command-stdout>Set effort level to high</local-command-stdout>\",\"timestamp\":\"2026-03-06T10:00:01Z\"}\n",
                "{\"message\":{\"role\":\"user\",\"content\":\"继续规划\"},\"timestamp\":\"2026-03-06T10:00:02Z\"}\n"
            ),
        )
        .expect("write session");

        let messages = load_messages(&path).expect("load ok");

        let human: Vec<&SessionMessage> = messages
            .iter()
            .filter(|m| !m.injected && m.role == "user")
            .collect();
        assert_eq!(human.len(), 1, "only the real prompt is a user message");
        assert_eq!(human[0].content, "继续规划");

        let command = messages
            .iter()
            .find_map(|m| {
                m.blocks.iter().find_map(|b| match b {
                    SessionBlock::Command { label, output } => Some((label, output)),
                    _ => None,
                })
            })
            .expect("a command event is projected");
        assert_eq!(command.0, "/effort high");
        assert_eq!(command.1.as_deref(), Some("Set effort level to high"));
    }

    #[test]
    fn tool_use_and_result_pair_into_readable_blocks() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("s.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"Bash\",\"input\":{\"command\":\"ls -la\"}}]},\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
                "{\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"tool_result\",\"tool_use_id\":\"toolu_1\",\"content\":\"total 4\",\"is_error\":false}]},\"timestamp\":\"2026-03-06T10:00:01Z\"}\n"
            ),
        )
        .expect("write session");

        let messages = load_messages(&path).expect("load ok");

        assert!(messages[0].blocks.iter().any(|b| matches!(
            b,
            SessionBlock::ToolCall { name, target, .. }
                if name == "Bash" && target.as_deref() == Some("ls -la")
        )));
        assert!(messages[1].blocks.iter().any(|b| matches!(
            b,
            SessionBlock::ToolResult { call_id: Some(id), text, failed: false, .. }
                if id == "toolu_1" && text == "total 4"
        )));
    }

    #[test]
    fn injected_context_is_marked_not_shown_as_user_text() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("s.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"message\":{\"role\":\"user\",\"content\":\"<environment_context><cwd>/tmp</cwd></environment_context>\"},\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
                "{\"message\":{\"role\":\"user\",\"content\":\"<system-reminder>opened a.rs</system-reminder>\"},\"timestamp\":\"2026-03-06T10:00:01Z\"}\n",
                "{\"message\":{\"role\":\"user\",\"content\":\"真实问题\"},\"timestamp\":\"2026-03-06T10:00:02Z\"}\n"
            ),
        )
        .expect("write session");

        let messages = load_messages(&path).expect("load ok");
        let visible: Vec<&SessionMessage> = messages.iter().filter(|m| !m.injected).collect();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].content, "真实问题");
        assert!(messages.iter().any(|m| m.injected));
    }

    #[test]
    fn delete_session_removes_main_file_and_sidecar_directory() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("abc123-session.jsonl");
        let sidecar = temp.path().join("abc123-session");
        let subagents = sidecar.join("subagents");
        let tool_results = sidecar.join("tool-results");

        std::fs::create_dir_all(&subagents).expect("create subagents");
        std::fs::create_dir_all(&tool_results).expect("create tool-results");
        std::fs::write(subagents.join("agent-1.jsonl"), "{}").expect("write subagent");
        std::fs::write(tool_results.join("tool-1.txt"), "result").expect("write tool result");
        std::fs::write(
            &path,
            concat!(
                "{\"sessionId\":\"session-123\",\"cwd\":\"/tmp/project\",\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
                "{\"message\":{\"role\":\"user\",\"content\":\"hello\"},\"timestamp\":\"2026-03-06T10:01:00Z\"}\n"
            ),
        )
        .expect("write session");

        delete_session(temp.path(), &path, "session-123").expect("delete session");

        assert!(!path.exists());
        assert!(!sidecar.exists());
    }

    #[test]
    fn load_messages_tool_use_shows_as_assistant() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"Write\",\"input\":{\"file_path\":\"a.txt\"}}]},\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
                "{\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"tool_result\",\"tool_use_id\":\"toolu_1\",\"content\":\"File written\"}]},\"timestamp\":\"2026-03-06T10:00:01Z\"}\n",
            ),
        )
        .expect("write");

        let msgs = load_messages(&path).expect("load");
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].role, "assistant");
        assert!(msgs[0].blocks.iter().any(|b| matches!(
            b,
            SessionBlock::ToolCall { name, target, .. }
                if name == "Write" && target.as_deref() == Some("a.txt")
        )));
        assert_eq!(msgs[1].role, "tool");
        assert!(msgs[1].blocks.iter().any(|b| matches!(
            b,
            SessionBlock::ToolResult { call_id: Some(id), text, .. }
                if id == "toolu_1" && text == "File written"
        )));
    }

    #[test]
    fn load_messages_mixed_text_and_tool_use() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session.jsonl");
        std::fs::write(
            &path,
            "{\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"Let me help.\"},{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"Read\",\"input\":{}}]},\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
        )
        .expect("write");

        let msgs = load_messages(&path).expect("load");
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].role, "assistant");
        assert_eq!(msgs[0].content, "Let me help.");
        assert!(msgs[0].blocks.iter().any(|b| matches!(
            b,
            SessionBlock::ToolCall { name, .. } if name == "Read"
        )));
    }

    #[test]
    fn load_messages_mixed_user_tool_result_and_text_stays_user() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session.jsonl");
        std::fs::write(
            &path,
            "{\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"tool_result\",\"tool_use_id\":\"toolu_1\",\"content\":\"result\"},{\"type\":\"text\",\"text\":\"Please continue\"}]},\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
        )
        .expect("write");

        let msgs = load_messages(&path).expect("load");
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].role, "user");
        assert!(msgs[0].content.contains("Please continue"));
    }

    #[test]
    fn parse_session_uses_first_user_message_as_title() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session-abc.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"sessionId\":\"session-abc\",\"cwd\":\"/tmp/project\",\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
                "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"How do I deploy?\"},\"sessionId\":\"session-abc\",\"timestamp\":\"2026-03-06T10:01:00Z\"}\n",
                "{\"type\":\"assistant\",\"message\":{\"role\":\"assistant\",\"content\":\"Here is how...\"},\"timestamp\":\"2026-03-06T10:02:00Z\"}\n",
            ),
        )
        .expect("write");

        let meta = parse_session(&path).unwrap();
        assert_eq!(meta.title.as_deref(), Some("How do I deploy?"));
    }

    #[test]
    fn parse_session_custom_title_overrides_first_message() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session-def.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"sessionId\":\"session-def\",\"cwd\":\"/tmp/project\",\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
                "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"fix something\"},\"sessionId\":\"session-def\",\"timestamp\":\"2026-03-06T10:01:00Z\"}\n",
                "{\"type\":\"assistant\",\"message\":{\"role\":\"assistant\",\"content\":\"Done.\"},\"timestamp\":\"2026-03-06T10:02:00Z\"}\n",
                "{\"type\":\"custom-title\",\"customTitle\":\"fix-login-bug\",\"sessionId\":\"session-def\"}\n",
            ),
        )
        .expect("write");

        let meta = parse_session(&path).unwrap();
        assert_eq!(meta.title.as_deref(), Some("fix-login-bug"));
    }

    #[test]
    fn parse_session_falls_back_to_dir_basename() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session-ghi.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"sessionId\":\"session-ghi\",\"cwd\":\"/tmp/my-project\",\"timestamp\":\"2026-03-06T10:00:00Z\"}\n",
                "{\"type\":\"assistant\",\"message\":{\"role\":\"assistant\",\"content\":\"Hello\"},\"timestamp\":\"2026-03-06T10:01:00Z\"}\n",
            ),
        )
        .expect("write");

        let meta = parse_session(&path).unwrap();
        // No user message and no custom-title → falls back to dir basename
        assert_eq!(meta.title.as_deref(), Some("my-project"));
    }

    #[test]
    fn parse_session_truncates_long_title() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session-trunc.jsonl");
        let long_msg = "a".repeat(200);
        std::fs::write(
            &path,
            format!(
                "{{\"sessionId\":\"session-trunc\",\"cwd\":\"/tmp/p\",\"timestamp\":\"2026-03-06T10:00:00Z\"}}\n\
                 {{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"{long_msg}\"}},\"sessionId\":\"session-trunc\",\"timestamp\":\"2026-03-06T10:01:00Z\"}}\n",
            ),
        )
        .expect("write");

        let meta = parse_session(&path).unwrap();
        let title = meta.title.unwrap();
        assert!(title.len() <= TITLE_MAX_CHARS + 3); // +3 for "..."
        assert!(title.ends_with("..."));
    }

    #[test]
    fn parse_session_new_format_with_snapshot() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session-new.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"type\":\"file-history-snapshot\",\"messageId\":\"msg-1\",\"snapshot\":{},\"isSnapshotUpdate\":false}\n",
                "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"请帮我重构这个函数\"},\"sessionId\":\"session-new\",\"timestamp\":\"2026-03-06T10:00:00Z\",\"cwd\":\"/tmp/project\"}\n",
                "{\"type\":\"assistant\",\"message\":{\"role\":\"assistant\",\"content\":\"OK\"},\"timestamp\":\"2026-03-06T10:01:00Z\",\"cwd\":\"/tmp/project\"}\n",
            ),
        )
        .expect("write");

        let meta = parse_session(&path).unwrap();
        assert_eq!(meta.title.as_deref(), Some("请帮我重构这个函数"));
    }

    #[test]
    fn parse_session_skips_command_caveat_and_slash_commands() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session-clear.jsonl");
        std::fs::write(
            &path,
            concat!(
                "{\"type\":\"file-history-snapshot\",\"messageId\":\"msg-1\",\"snapshot\":{},\"isSnapshotUpdate\":false}\n",
                "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"<local-command-caveat>Caveat: The messages below were generated by the user while running local commands.</local-command-caveat>\"},\"sessionId\":\"session-clear\",\"timestamp\":\"2026-03-06T10:00:00Z\",\"cwd\":\"/tmp/project\"}\n",
                "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"<command-name>/clear</command-name>\\n<command-message>clear</command-message>\"},\"sessionId\":\"session-clear\",\"timestamp\":\"2026-03-06T10:00:01Z\",\"cwd\":\"/tmp/project\"}\n",
                "{\"type\":\"assistant\",\"message\":{\"role\":\"assistant\",\"content\":\"Done.\"},\"timestamp\":\"2026-03-06T10:00:02Z\",\"cwd\":\"/tmp/project\"}\n",
                "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"帮我看看工作区的改动\"},\"sessionId\":\"session-clear\",\"timestamp\":\"2026-03-06T10:01:00Z\",\"cwd\":\"/tmp/project\"}\n",
            ),
        )
        .expect("write");

        let meta = parse_session(&path).unwrap();
        assert_eq!(meta.title.as_deref(), Some("帮我看看工作区的改动"));
    }
}
