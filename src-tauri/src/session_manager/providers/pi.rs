use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::session_manager::readable;
use crate::session_manager::{SessionBlock, SessionMessage, SessionMeta};

use super::utils::{
    extract_text, parse_timestamp_to_ms, read_head_tail_lines, truncate_summary, TITLE_MAX_CHARS,
};

const PROVIDER_ID: &str = "pi";

/// pi 会话根目录: `~/.pi/agent/sessions`(尊重测试 home 注入)
pub fn get_pi_sessions_root() -> PathBuf {
    crate::config::get_home_dir()
        .join(".pi")
        .join("agent")
        .join("sessions")
}

/// 扫描 pi 会话:目录名是 cwd 的转义形式,每个项目目录下是 *.jsonl
/// 只读,不创建任何目录/文件(ADR 0008)。
pub fn scan_sessions() -> Vec<SessionMeta> {
    let root = get_pi_sessions_root();
    if !root.is_dir() {
        return Vec::new();
    }

    let entries = match std::fs::read_dir(&root) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };

    let mut sessions = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let files = match std::fs::read_dir(&path) {
            Ok(f) => f,
            Err(_) => continue,
        };

        for file_entry in files.flatten() {
            let file_path = file_entry.path();
            if file_path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                continue;
            }
            if let Some(meta) = parse_session_file(&file_path) {
                sessions.push(meta);
            }
        }
    }

    sessions.sort_by(|a, b| {
        let a_ts = a.last_active_at.or(a.created_at).unwrap_or(0);
        let b_ts = b.last_active_at.or(b.created_at).unwrap_or(0);
        b_ts.cmp(&a_ts)
    });
    sessions
}

/// 超过此长度的头行只提取时间戳，不做完整 JSON 解析。
///
/// pi 的 jsonl 里最肥的是 `toolResult`，单行可达数百 KB，而扫描只需要
/// `session` 头、时间戳与首条真人消息。
const MAX_PARSED_LINE_BYTES: usize = 16 * 1024;

fn parse_session_file(path: &Path) -> Option<SessionMeta> {
    let (head, tail) = read_head_tail_lines(path, 60, 10).ok()?;

    let mut session_id: Option<String> = None;
    let mut cwd: Option<String> = None;
    let mut first_ts: Option<i64> = None;
    let mut last_ts: Option<i64> = None;
    let mut first_user_msg: Option<String> = None;

    for line in &head {
        if line.trim().is_empty() {
            continue;
        }

        // 元数据齐了就不再结构解析剩余头行；巨型行同理。两者都只补时间戳。
        let metadata_done = session_id.is_some() && cwd.is_some() && first_user_msg.is_some();
        if metadata_done || line.len() > MAX_PARSED_LINE_BYTES {
            if let Some(ts) = lightweight_timestamp(line) {
                if first_ts.is_none() {
                    first_ts = Some(ts);
                }
                last_ts = Some(ts);
            }
            continue;
        }

        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };

        let ts = value.get("timestamp").and_then(parse_timestamp_to_ms);
        if first_ts.is_none() {
            first_ts = ts;
        }
        if ts.is_some() {
            last_ts = ts;
        }

        match value.get("type").and_then(Value::as_str).unwrap_or("") {
            "session" => {
                if session_id.is_none() {
                    session_id = value.get("id").and_then(Value::as_str).map(str::to_string);
                }
                if cwd.is_none() {
                    cwd = value
                        .get("cwd")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string);
                }
            }
            "message" if first_user_msg.is_none() => {
                if let Some(message) = value.get("message") {
                    let role = message.get("role").and_then(Value::as_str);
                    if role == Some("user") {
                        let text = message.get("content").map(extract_text).unwrap_or_default();
                        // 纯包装/注入消息不能成为标题，继续找真人首句
                        if let Some(human) = readable::human_text(&text) {
                            first_user_msg =
                                Some(truncate_summary(&human, TITLE_MAX_CHARS).to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // 大文件用尾部补一次最近时间
    for line in tail.iter().rev() {
        if line.trim().is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if let Some(ts) = value.get("timestamp").and_then(parse_timestamp_to_ms) {
            if last_ts.map(|current| ts > current).unwrap_or(true) {
                last_ts = Some(ts);
            }
            break;
        }
    }

    // 文件名: `<ISO 时间>_<session id>.jsonl`
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let session_id = session_id
        .or_else(|| stem.split_once('_').map(|(_, id)| id.to_string()))
        .unwrap_or_else(|| stem.to_string());

    let source_path = path.to_string_lossy().to_string();
    let resume_command = Some(format!("pi --session '{source_path}'"));

    Some(SessionMeta {
        provider_id: PROVIDER_ID.to_string(),
        session_id,
        title: first_user_msg.clone(),
        summary: first_user_msg,
        project_dir: cwd.or_else(|| project_dir_from_folder(path)),
        created_at: first_ts,
        last_active_at: last_ts.or(first_ts),
        source_path: Some(source_path),
        resume_command,
    })
}

/// 从超长行里只取 `timestamp` 字段，避免把整行解析成 `Value`。
///
/// pi 的每行都是 `{"type":...,"timestamp":"<RFC3339>", ...}`，顶层字段在前，
/// 因此第一个 `"timestamp"` 就是扫描需要的那一个。
fn lightweight_timestamp(line: &str) -> Option<i64> {
    const KEY: &str = "\"timestamp\"";
    let after_key = &line[line.find(KEY)? + KEY.len()..];
    let rest = after_key.trim_start().strip_prefix(':')?.trim_start();

    let value = if let Some(inner) = rest.strip_prefix('"') {
        let end = inner.find('"')?;
        Value::String(inner[..end].to_string())
    } else {
        let end = rest
            .find(|c: char| c == ',' || c == '}' || c.is_whitespace())
            .unwrap_or(rest.len());
        let raw = &rest[..end];
        match raw.parse::<i64>() {
            Ok(n) => Value::Number(n.into()),
            Err(_) => Value::Number(serde_json::Number::from_f64(raw.parse::<f64>().ok()?)?),
        }
    };

    parse_timestamp_to_ms(&value)
}

/// 目录名是 pi 自己的 cwd 转义形式,不可逆(`-` 同时代表分隔符与字面连字符),
/// 所以此处只回退为目录原名;真文件里 `cwd` 字段总是存在。
fn project_dir_from_folder(path: &Path) -> Option<String> {
    let dir_name = path.parent()?.file_name()?.to_str()?;
    if dir_name.is_empty() {
        return None;
    }
    Some(dir_name.to_string())
}

/// 读取会话记录:pi 的 jsonl 每行是 {type, message: {role, content[]}}
///
/// 可读投影：thinking / toolCall / toolResult / image 转成结构化块；
/// Skill 定义等包装内容标记为注入，真人文本单独成条。
pub fn load_messages(path: &Path) -> Result<Vec<SessionMessage>, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open session file: {e}"))?;
    let reader = BufReader::new(file);
    let mut messages = Vec::new();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };

        // 非对话记录（model_change / thinking_level_change / custom …）不进入正文
        if value.get("type").and_then(Value::as_str) != Some("message") {
            continue;
        }
        let Some(message) = value.get("message") else {
            continue;
        };

        let Some(role) = message.get("role").and_then(Value::as_str) else {
            continue;
        };

        let ts = message
            .get("timestamp")
            .and_then(parse_timestamp_to_ms)
            .or_else(|| value.get("timestamp").and_then(parse_timestamp_to_ms));

        match role {
            "assistant" => project_assistant(message, ts, &mut messages),
            "user" => project_user(message, ts, &mut messages),
            "toolResult" => project_tool_result(message, ts, &mut messages),
            "system" => {
                // system 段落属上下文而非对话，仅保留有正文的那些并标注入
                let text = message.get("content").map(extract_text).unwrap_or_default();
                if !text.trim().is_empty() {
                    messages.push(injected_message("system", text, ts));
                }
            }
            _ => {
                if let Some(content) = human_or_label(message) {
                    messages.push(SessionMessage::text(role, content, ts));
                }
            }
        }
    }

    Ok(messages)
}

/// 一条消息的可读纯文本：真人文本优先，纯包装降为语义标签。
fn human_or_label(message: &Value) -> Option<String> {
    let content = message.get("content")?;
    let raw = extract_text(content);
    readable::human_text(&raw).or_else(|| readable::semantic_label(&raw))
}

fn injected_message(role: &str, content: String, ts: Option<i64>) -> SessionMessage {
    SessionMessage {
        role: role.to_string(),
        content,
        ts,
        injected: true,
        ..Default::default()
    }
}

fn project_assistant(message: &Value, ts: Option<i64>, out: &mut Vec<SessionMessage>) {
    let mut blocks = Vec::new();
    if let Some(Value::Array(items)) = message.get("content") {
        for item in items {
            match item.get("type").and_then(Value::as_str).unwrap_or("") {
                "thinking" => {
                    let text = item
                        .get("thinking")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim();
                    if !text.is_empty() {
                        blocks.push(SessionBlock::Text {
                            text: format!("[thinking] {text}"),
                        });
                    }
                }
                "toolCall" => {
                    let name = item
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("tool")
                        .to_string();
                    let id = item
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    blocks.push(SessionBlock::ToolCall {
                        id,
                        name,
                        target: tool_target(item.get("arguments")),
                    });
                }
                _ => {
                    if let Some(text) = item.get("text").and_then(Value::as_str) {
                        let text = text.trim();
                        if !text.is_empty() {
                            blocks.push(SessionBlock::Text {
                                text: text.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    if blocks.is_empty() {
        return;
    }
    let content = block_text(&blocks);
    out.push(SessionMessage {
        role: "assistant".to_string(),
        content,
        ts,
        blocks,
        ..Default::default()
    });
}

fn project_user(message: &Value, ts: Option<i64>, out: &mut Vec<SessionMessage>) {
    let mut blocks = Vec::new();
    let mut raw_text = String::new();

    if let Some(Value::Array(items)) = message.get("content") {
        for item in items {
            match item.get("type").and_then(Value::as_str).unwrap_or("") {
                "image" => blocks.push(image_block(item)),
                "text" => {
                    raw_text.push_str(item.get("text").and_then(Value::as_str).unwrap_or_default())
                }
                _ => {}
            }
        }
    } else if let Some(text) = message.get("content").and_then(Value::as_str) {
        raw_text.push_str(text);
    }

    // 图片占位符携带本地路径：转成可读图块，原文不再展示
    let (cleaned, placeholders) = readable::take_image_placeholders(&raw_text);
    raw_text = cleaned;
    blocks.extend(placeholders.into_iter().map(|image| SessionBlock::Image {
        path: image.path,
        label: image.label,
        media_type: Some("image".to_string()),
    }));

    // Skill 定义属于注入上下文，真人提示词单独成条
    let human = match readable::split_skill_wrapper(&raw_text) {
        Some((wrapper, rest)) => {
            out.push(injected_message("system", wrapper, ts));
            readable::human_text(&rest)
        }
        None => readable::human_text(&raw_text),
    };

    let has_images = blocks
        .iter()
        .any(|b| matches!(b, SessionBlock::Image { .. }));
    if let Some(human) = human {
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
        return;
    }

    if has_images {
        let label = readable::semantic_label(&raw_text).unwrap_or_else(|| "Image".to_string());
        out.push(SessionMessage {
            role: "user".to_string(),
            content: label,
            ts,
            blocks,
            ..Default::default()
        });
    } else if !raw_text.trim().is_empty() {
        out.push(injected_message("user", raw_text.trim().to_string(), ts));
    }
}

fn project_tool_result(message: &Value, ts: Option<i64>, out: &mut Vec<SessionMessage>) {
    let call_id = message
        .get("toolCallId")
        .and_then(Value::as_str)
        .map(str::to_string);
    let name = message
        .get("toolName")
        .and_then(Value::as_str)
        .map(str::to_string);
    let failed = message
        .get("isError")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut blocks = Vec::new();
    if let Some(Value::Array(items)) = message.get("content") {
        let mut texts = Vec::new();
        for item in items {
            match item.get("type").and_then(Value::as_str).unwrap_or("") {
                "image" => blocks.push(image_block(item)),
                _ => {
                    if let Some(text) = item.get("text").and_then(Value::as_str) {
                        texts.push(text.to_string());
                    }
                }
            }
        }
        blocks.insert(
            0,
            SessionBlock::ToolResult {
                call_id,
                name,
                text: texts.join("\n"),
                failed,
            },
        );
    } else if let Some(text) = message.get("content").and_then(Value::as_str) {
        blocks.push(SessionBlock::ToolResult {
            call_id,
            name,
            text: text.to_string(),
            failed,
        });
    }

    if blocks.is_empty() {
        return;
    }
    let content = block_text(&blocks);
    out.push(SessionMessage {
        role: "tool".to_string(),
        content,
        ts,
        blocks,
        ..Default::default()
    });
}

/// 图片块：只保留媒体类型与说明，绝不内联 base64。
fn image_block(item: &Value) -> SessionBlock {
    SessionBlock::Image {
        path: None,
        label: item.get("alt").and_then(Value::as_str).map(str::to_string),
        media_type: item
            .get("mimeType")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| Some("image/png".to_string())),
    }
}

/// 工具调用的可读目标：命令 > 路径 > 描述 > 搜索词。
fn tool_target(arguments: Option<&Value>) -> Option<String> {
    let arguments = arguments?;
    for key in [
        "command",
        "filePath",
        "path",
        "description",
        "pattern",
        "query",
    ] {
        if let Some(value) = arguments.get(key).and_then(Value::as_str) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

/// 块的纯文本投影（供目录预览与旧前端降级）。
fn block_text(blocks: &[SessionBlock]) -> String {
    blocks
        .iter()
        .filter_map(|block| match block {
            SessionBlock::Text { text } => Some(text.clone()),
            SessionBlock::ToolResult { text, .. } => Some(text.clone()),
            _ => None,
        })
        .filter(|text| !text.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// 删除单个会话文件(路径已由上层校验在其根内)
pub fn delete_session(_root: &Path, path: &Path, _session_id: &str) -> Result<bool, String> {
    std::fs::remove_file(path)
        .map_err(|e| format!("Failed to delete pi session file {}: {e}", path.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::io::Write;
    use tempfile::tempdir;

    fn write_session(dir: &Path, name: &str, lines: &[&str]) -> PathBuf {
        let path = dir.join(name);
        let mut f = File::create(&path).expect("create session file");
        for line in lines {
            writeln!(f, "{line}").unwrap();
        }
        f.flush().unwrap();
        path
    }

    #[test]
    fn lightweight_timestamp_matches_full_parse() {
        let padding = "x".repeat(MAX_PARSED_LINE_BYTES);
        let line = format!(
            r#"{{"type":"message","timestamp":"2026-09-25T09:02:47.471Z","message":{{"role":"toolResult","content":[{{"type":"text","text":"{padding}"}}]}}}}"#
        );

        let full = serde_json::from_str::<Value>(&line)
            .expect("fixture parses")
            .get("timestamp")
            .and_then(parse_timestamp_to_ms);

        assert!(line.len() > MAX_PARSED_LINE_BYTES);
        assert_eq!(full, lightweight_timestamp(&line));
    }

    #[test]
    fn numeric_timestamp_is_extracted_without_full_parse() {
        let padding = "x".repeat(MAX_PARSED_LINE_BYTES);
        let line = format!(
            r#"{{"type":"message","timestamp":1789000000000,"message":{{"role":"toolResult","text":"{padding}"}}}}"#
        );

        assert_eq!(lightweight_timestamp(&line), Some(1_789_000_000_000));
    }

    #[test]
    fn giant_tool_result_line_does_not_disturb_metadata() {
        let dir = tempdir().expect("tempdir");
        let padding = "y".repeat(MAX_PARSED_LINE_BYTES * 2);
        let giant = format!(
            r#"{{"type":"message","timestamp":"2026-09-25T10:00:00.000Z","message":{{"role":"toolResult","content":[{{"type":"text","text":"{padding}"}}]}}}}"#
        );
        let path = write_session(
            dir.path(),
            "2026-09-25T09-02-47-471Z_abc.jsonl",
            &[
                r#"{"type":"session","id":"abc","cwd":"K:\\Projects\\dev\\k-switch","timestamp":"2026-09-25T09:02:47.471Z"}"#,
                r#"{"type":"message","message":{"role":"user","content":[{"type":"text","text":"real question"}]},"timestamp":"2026-09-25T09:02:48.000Z"}"#,
                giant.as_str(),
            ],
        );

        let meta = parse_session_file(&path).expect("session parses");
        assert_eq!(meta.session_id, "abc");
        assert_eq!(meta.title.as_deref(), Some("real question"));
        assert_eq!(
            meta.project_dir.as_deref(),
            Some(r"K:\Projects\dev\k-switch")
        );
        assert_eq!(meta.created_at, Some(1_790_326_967_471));
        assert_eq!(meta.last_active_at, Some(1_790_330_400_000));
    }

    #[test]
    fn parse_session_file_reads_metadata_and_first_user_message() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(
            dir.path(),
            "2026-09-14T05-37-37-047Z_01a09e6b.jsonl",
            &[
                r#"{"type":"session","version":3,"id":"01a09e6b","timestamp":"2026-09-14T05:37:37.047Z","cwd":"K:\\Projects\\dev\\k-switch"}"#,
                r#"{"type":"model_change","id":"a","timestamp":"2026-09-14T05:37:41.529Z","provider":"PM","modelId":"kimi-k3"}"#,
                r#"{"type":"message","id":"b","timestamp":"2026-09-14T05:38:35.907Z","message":{"role":"user","content":[{"type":"text","text":"继续规划"}],"timestamp":1789364314594}}"#,
                r#"{"type":"message","id":"c","timestamp":"2026-09-14T05:39:00.000Z","message":{"role":"assistant","content":[{"type":"text","text":"好的"}]}}"#,
            ],
        );

        let meta = parse_session_file(&path).expect("parse ok");
        assert_eq!(meta.provider_id, "pi");
        assert_eq!(meta.session_id, "01a09e6b");
        assert_eq!(
            meta.project_dir.as_deref(),
            Some("K:\\Projects\\dev\\k-switch")
        );
        assert_eq!(meta.title.as_deref(), Some("继续规划"));
        // 末条消息的 ISO 时间晚于 user 消息内部的毫秒值
        assert_eq!(meta.last_active_at, Some(1789364340000));
        assert_eq!(
            meta.resume_command
                .expect("resume command")
                .starts_with("pi --session '"),
            true
        );
    }

    #[test]
    fn parse_session_file_falls_back_to_folder_derived_project_dir() {
        let dir = tempdir().expect("tempdir");
        let project = dir.path().join("--K--Projects-dev-k-switch--");
        std::fs::create_dir_all(&project).unwrap();
        let path = write_session(
            &project,
            "session_abc.jsonl",
            &[r#"{"type":"session","id":"abc","timestamp":"2026-09-14T05:37:37.047Z"}"#],
        );

        let meta = parse_session_file(&path).expect("parse ok");
        assert_eq!(
            meta.project_dir.as_deref(),
            Some("--K--Projects-dev-k-switch--")
        );
        assert_eq!(meta.session_id, "abc");
    }

    #[test]
    fn parse_session_file_survives_broken_lines() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(
            dir.path(),
            "broken.jsonl",
            &[
                "not-json",
                r#"{"type":"session","id":"x","timestamp":"2026-09-14T05:37:37.047Z"}"#,
                "{半截",
                r#"{"type":"message","message":{"role":"user","content":"hi"}}"#,
            ],
        );

        let meta = parse_session_file(&path).expect("still parses");
        assert_eq!(meta.session_id, "x");
        assert_eq!(meta.title.as_deref(), Some("hi"));
    }

    #[test]
    #[serial]
    fn scan_sessions_returns_empty_without_creating_dir() {
        let tmp = tempdir().expect("tempdir");
        std::env::set_var("CC_SWITCH_TEST_HOME", tmp.path());
        let root = get_pi_sessions_root();
        assert!(!root.exists());

        let sessions = scan_sessions();
        assert!(sessions.is_empty());
        // 只读:不得创建
        assert!(!root.exists());

        std::env::remove_var("CC_SWITCH_TEST_HOME");
    }

    #[test]
    fn load_messages_skips_non_message_records() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(
            dir.path(),
            "s.jsonl",
            &[
                r#"{"type":"session","id":"s"}"#,
                r#"{"type":"model_change","provider":"PM"}"#,
                r#"{"type":"message","message":{"role":"user","content":[{"type":"text","text":"问题"}]}}"#,
                r#"{"type":"message","message":{"role":"assistant","content":[{"type":"text","text":"回答"},{"type":"toolCall","id":"bash:0","name":"bash","arguments":{"command":"pwd"}}]}}"#,
            ],
        );

        let messages = load_messages(&path).expect("load ok");
        // 非 message 记录被跳过；文本与工具调用共存时两者都保留
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, "user");
        assert_eq!(messages[0].content, "问题");
        assert_eq!(messages[1].role, "assistant");
        assert_eq!(messages[1].content, "回答");
        assert!(messages[1]
            .blocks
            .iter()
            .any(|b| matches!(b, SessionBlock::ToolCall { name, .. } if name == "bash")));
    }

    #[test]
    fn load_messages_pairs_tool_calls_with_results() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(
            dir.path(),
            "s.jsonl",
            &[
                r#"{"type":"session","id":"s"}"#,
                r#"{"type":"message","message":{"role":"user","content":[{"type":"text","text":"列文件"}]}}"#,
                r#"{"type":"message","message":{"role":"assistant","content":[{"type":"thinking","thinking":"先看目录"},{"type":"toolCall","id":"bash:0","name":"bash","arguments":{"command":"ls -la"}}]}}"#,
                r#"{"type":"message","message":{"role":"toolResult","toolCallId":"bash:0","toolName":"bash","content":[{"type":"text","text":"total 4"}],"isError":false}}"#,
            ],
        );

        let messages = load_messages(&path).expect("load ok");
        assert_eq!(messages.len(), 3);

        // 真人提问保持纯文本
        assert_eq!(messages[0].role, "user");
        assert_eq!(messages[0].content, "列文件");
        assert!(!messages[0].injected);

        // assistant：思考与工具调用成块，可读目标取命令
        assert_eq!(messages[1].role, "assistant");
        assert!(
            messages[1]
                .blocks
                .iter()
                .any(|b| matches!(b, SessionBlock::ToolCall { name, target, .. } if name == "bash" && target.as_deref() == Some("ls -la"))),
            "tool call must expose a readable target: {:?}",
            messages[1].blocks
        );

        // toolResult：与调用配对，标记失败状态
        assert_eq!(messages[2].role, "tool");
        assert!(
            messages[2].blocks.iter().any(|b| matches!(b, SessionBlock::ToolResult { call_id: Some(id), name: Some(name), text, failed: false } if id == "bash:0" && name == "bash" && text == "total 4")),
            "tool result must pair with its call: {:?}",
            messages[2].blocks
        );
    }

    #[test]
    fn skill_wrapper_becomes_injected_while_prompt_stays_human() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(
            dir.path(),
            "s.jsonl",
            &[
                r#"{"type":"session","id":"s"}"#,
                r#"{"type":"message","message":{"role":"user","content":[{"type":"text","text":"<skill name=\"grill-me\" location=\"/s/SKILL.md\">\nInterview me.\n</skill>\n\n读帖子，优化 pi"}]}}"#,
            ],
        );

        let messages = load_messages(&path).expect("load ok");
        let human = messages
            .iter()
            .find(|m| !m.injected && m.role == "user")
            .expect("a human message remains");
        assert_eq!(human.content, "读帖子，优化 pi");

        let injected = messages
            .iter()
            .find(|m| m.injected)
            .expect("skill definition is injected");
        assert!(injected.content.contains("Interview me."));
    }

    #[test]
    fn image_only_message_does_not_become_a_title() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(
            dir.path(),
            "s.jsonl",
            &[
                r#"{"type":"session","id":"s","cwd":"K:\\Projects\\demo"}"#,
                r#"{"type":"message","message":{"role":"user","content":[{"type":"text","text":"<image name=[Image #1] path=\"K:\\a.png\">"},{"type":"image","data":"AAAA","mimeType":"image/png"}]}}"#,
                r#"{"type":"message","message":{"role":"user","content":[{"type":"text","text":"真正的首句"}]}}"#,
            ],
        );

        let meta = parse_session_file(&path).expect("parse ok");
        assert_eq!(meta.title.as_deref(), Some("真正的首句"));
    }

    #[test]
    fn unpaired_tool_result_does_not_break_loading() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(
            dir.path(),
            "s.jsonl",
            &[
                r#"{"type":"session","id":"s"}"#,
                r#"{"type":"message","message":{"role":"toolResult","toolCallId":"missing:0","toolName":"bash","content":[{"type":"text","text":"orphan output"}]}}"#,
            ],
        );

        let messages = load_messages(&path).expect("load survives orphan results");
        assert_eq!(messages.len(), 1);
        assert!(messages[0].blocks.iter().any(
            |b| matches!(b, SessionBlock::ToolResult { call_id: Some(id), .. } if id == "missing:0")
        ));
    }

    #[test]
    fn image_data_is_never_inlined_into_blocks() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(
            dir.path(),
            "s.jsonl",
            &[
                r#"{"type":"session","id":"s"}"#,
                r#"{"type":"message","message":{"role":"user","content":[{"type":"text","text":"看图"},{"type":"image","data":"BASE64SECRET","mimeType":"image/png"}]}}"#,
            ],
        );

        let messages = load_messages(&path).expect("load ok");
        let rendered = format!("{:?}", messages);
        assert!(
            !rendered.contains("BASE64SECRET"),
            "base64 image payload must not leak into message blocks"
        );
        assert!(messages[0].blocks.iter().any(
            |b| matches!(b, SessionBlock::Image { media_type: Some(mt), .. } if mt == "image/png")
        ));
    }

    #[test]
    fn delete_session_removes_the_file() {
        let dir = tempdir().expect("tempdir");
        let path = write_session(dir.path(), "s.jsonl", &[r#"{"type":"session"}"#]);
        assert!(path.exists());

        delete_session(dir.path(), &path, "s").expect("delete ok");
        assert!(!path.exists());
    }
}
