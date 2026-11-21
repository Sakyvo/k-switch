//! 会话可读投影：把 provider 原始文本清理成真人可读内容。
//!
//! 标题、摘要与详情共用这里的规则，前端不再重复解析。

/// 会被上游当作上下文注入、而不是用户亲手输入的标签。
const INJECTION_TAGS: &[&str] = &[
    "environment_context",
    "local-command-caveat",
    "local-command-stdout",
    "local-command-stderr",
    "system-reminder",
    "task-notification",
    "multi_agent_role",
    "multi_agent_mode",
    "permissions instructions",
    "user_instructions",
    "INSTRUCTIONS",
];

/// 打开标签之后的正文（第一处）。
fn tag_body<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close).map_or(text.len(), |i| start + i);
    Some(text[start..end].trim())
}

/// 文本是否以该标签打开（允许带属性）。
fn opens_with_tag(text: &str, tag: &str) -> bool {
    let head = format!("<{tag}");
    text.starts_with(&head)
        && matches!(
            text[head.len()..].chars().next(),
            Some('>') | Some(' ') | Some('\t') | Some('\n') | Some('\r') | Some('/')
        )
}

/// 去掉所有 `<...>` 标签后的剩余文本。
fn without_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for ch in text.chars() {
        match ch {
            '<' => depth += 1,
            '>' if depth > 0 => depth -= 1,
            other if depth == 0 => out.push(other),
            _ => {}
        }
    }
    out
}

/// pi Skill 包装：`<skill name="x" location="y">…</skill>` 之后才是真人提示词。
/// 返回 (包装定义, 真人文本)。
pub fn split_skill_wrapper(text: &str) -> Option<(String, String)> {
    if !opens_with_tag(text, "skill") {
        return None;
    }
    let end = text.find("</skill>")? + "</skill>".len();
    let wrapper = text[..end].to_string();
    let human = text[end..].trim().to_string();
    Some((wrapper, human))
}

/// `<command-name>/effort</command-name><command-args>high</command-args>` → `/effort high`
pub fn slash_command(text: &str) -> Option<String> {
    let name = tag_body(text, "command-name")?.trim();
    if name.is_empty() {
        return None;
    }
    let args = tag_body(text, "command-args").unwrap_or_default().trim();
    Some(if args.is_empty() {
        name.to_string()
    } else {
        format!("{name} {args}")
    })
}

/// `<local-command-stdout>…</local-command-stdout>` 的正文
pub fn local_command_output(text: &str) -> Option<String> {
    tag_body(text, "local-command-stdout")
        .or_else(|| tag_body(text, "local-command-stderr"))
        .map(str::to_string)
        .filter(|body| !body.is_empty())
}

/// 系统/工具注入、不是用户亲手输入的文本。
pub fn is_injected(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with("# AGENTS.md") || trimmed.starts_with("# CLAUDE.md") {
        return true;
    }
    INJECTION_TAGS
        .iter()
        .any(|tag| opens_with_tag(trimmed, tag) || trimmed.starts_with(&format!("<{tag}>")))
}

/// 没有真人文本时的语义标签：图片占位、斜杠命令等。
pub fn semantic_label(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if opens_with_tag(trimmed, "image") {
        return Some("Image".to_string());
    }
    slash_command(trimmed)
}

/// 图片占位符：只保留路径与名称，绝不携带内联 base64。
#[derive(Debug, Clone, PartialEq)]
pub struct ImagePlaceholder {
    pub path: Option<String>,
    pub label: Option<String>,
}

/// 抽走 `<image name=[Image #1] path="…">` 占位符，返回剩余文本与图片引用。
pub fn take_image_placeholders(text: &str) -> (String, Vec<ImagePlaceholder>) {
    let mut images = Vec::new();
    let mut cleaned = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find("<image ") {
        let Some(rel_end) = rest[start..].find('>') else {
            break;
        };
        let end = start + rel_end + 1;
        cleaned.push_str(&rest[..start]);

        let tag = &rest[start..end];
        let path = attribute_value(tag, "path");
        let label = attribute_value(tag, "name").or_else(|| {
            path.as_deref()
                .and_then(|p| p.rsplit(['/', '\\']).next())
                .map(str::to_string)
        });
        images.push(ImagePlaceholder { path, label });

        rest = &rest[end..];
    }

    cleaned.push_str(rest);
    (cleaned.trim().to_string(), images)
}

/// 从标签里取属性值：`path="x"`、`name=[Image #1]`。
fn attribute_value(tag: &str, name: &str) -> Option<String> {
    let marker = format!("{name}=");
    let start = tag.find(&marker)? + marker.len();
    let tail = &tag[start..];

    let value = if let Some(stripped) = tail.strip_prefix('"') {
        stripped.split('"').next().unwrap_or_default().to_string()
    } else if let Some(stripped) = tail.strip_prefix('[') {
        stripped.split(']').next().unwrap_or_default().to_string()
    } else {
        tail.split(['>', ' '])
            .next()
            .unwrap_or_default()
            .to_string()
    };

    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// 一条消息里可作标题/正文的真人文本；纯包装返回 None。
pub fn human_text(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }

    let rest = match split_skill_wrapper(trimmed) {
        Some((_, human)) => human,
        None => trimmed.to_string(),
    };
    if rest.trim().is_empty() {
        return None;
    }
    if is_injected(&rest) {
        return None;
    }
    if local_command_output(&rest).is_some() {
        return None;
    }
    if slash_command(&rest).is_some() {
        return None;
    }
    if opens_with_tag(&rest, "image") || opens_with_tag(&rest, "skill") {
        return None;
    }
    // 只剩标签骨架（如 `<a></a>`）时不算真人文本
    if rest.starts_with('<') && without_tags(&rest).trim().is_empty() {
        return None;
    }

    Some(rest.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_wrapper_is_separated_from_human_prompt() {
        let raw = "<skill name=\"grill-me\" location=\"C:\\s\\SKILL.md\">\nReferences are relative to C:\\s.\n\nInterview me.\n</skill>\n\n读帖子，优化 pi\n重点在于上下文管理";
        let (wrapper, human) = split_skill_wrapper(raw).expect("skill wrapper detected");
        assert!(wrapper.starts_with("<skill"));
        assert_eq!(human, "读帖子，优化 pi\n重点在于上下文管理");
    }

    #[test]
    fn slash_command_is_rendered_as_command_line() {
        let raw = "<command-message>effort</command-message>\n<command-name>/effort</command-name>\n<command-args>high</command-args>";
        assert_eq!(slash_command(raw).as_deref(), Some("/effort high"));
    }

    #[test]
    fn local_command_output_body_is_extracted() {
        let raw = "<local-command-stdout>Set effort level to high</local-command-stdout>";
        assert_eq!(
            local_command_output(raw).as_deref(),
            Some("Set effort level to high")
        );
    }

    #[test]
    fn injected_text_is_recognised() {
        for raw in [
            "<environment_context>\n  <cwd>/tmp</cwd>\n</environment_context>",
            "<local-command-caveat>Caveat</local-command-caveat>",
            "<system-reminder>opened a.rs</system-reminder>",
            "# AGENTS.md instructions\n<INSTRUCTIONS>x</INSTRUCTIONS>",
            "<multi_agent_role>You are /root</multi_agent_role>",
            "<permissions instructions>sandbox</permissions instructions>",
        ] {
            assert!(is_injected(raw), "should be injected: {raw}");
        }
        assert!(!is_injected("修一下这个 bug"));
    }

    #[test]
    fn pure_wrappers_have_no_human_text_but_keep_a_label() {
        let image = "<image name=[Image #1] path=\"C:\\Users\\a\\PixPin.png\">";
        assert_eq!(human_text(image), None);
        assert_eq!(semantic_label(image).as_deref(), Some("Image"));

        let cmd = "<command-name>/effort</command-name>\n<command-message>effort</command-message>";
        assert_eq!(human_text(cmd), None);
        assert_eq!(semantic_label(cmd).as_deref(), Some("/effort"));
    }

    #[test]
    fn human_text_keeps_plain_prompts_untouched() {
        assert_eq!(human_text("  继续规划  ").as_deref(), Some("继续规划"));
    }
}
