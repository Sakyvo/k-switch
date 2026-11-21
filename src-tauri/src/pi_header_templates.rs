//! pi 请求头自定义模板库（K Switch 私有数据，不属于 pi 母配置）。
//!
//! 契约见 `.docs/spec/pi-header-templates.md`：模板是跨 pi 供应商复用的静态
//! 非认证请求头集合，一次性复制到供应商草稿；模板库保存在 K Switch 数据目录，
//! 不写 `models.json`、不引用 pi 插件或凭据。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::atomic_write;
use crate::error::AppError;

/// 模板库文件名（位于 K Switch 数据目录）
pub const TEMPLATES_FILE_NAME: &str = "pi-header-templates.json";
/// 当前 schema 版本；未来版本一律拒绝读取，避免静默覆盖
pub const SCHEMA_VERSION: u64 = 1;

/// 认证/会话凭据头：模板不接收
const FORBIDDEN_CREDENTIAL_HEADERS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "x-api-key",
    "api-key",
    "apikey",
    "cookie",
    "set-cookie",
    "x-auth-token",
];

/// 连接与传输控制头：模板不接收
const FORBIDDEN_TRANSPORT_HEADERS: &[&str] = &[
    "host",
    "content-length",
    "connection",
    "transfer-encoding",
    "content-encoding",
    "accept-encoding",
    "te",
    "trailer",
    "upgrade",
    "keep-alive",
    "proxy-connection",
];

/// 一个可复用的请求头模板
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PiHeaderTemplate {
    pub name: String,
    /// 保序的头集合
    pub headers: BTreeMap<String, String>,
}

/// 模板库文档
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TemplatesDocument {
    #[serde(rename = "schemaVersion")]
    schema_version: u64,
    templates: Vec<PiHeaderTemplate>,
}

/// 校验失败原因：只带错误码与行号/名称，绝不回显值
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateIssue {
    NameEmpty,
    NameDuplicate,
    HeaderNameInvalid(usize),
    HeaderValueInvalid(usize),
    HeaderDuplicate(usize),
    HeaderForbidden(usize),
}

impl TemplateIssue {
    /// 稳定的错误码（前端据此做 i18n，不含敏感值）
    pub fn code(&self) -> String {
        match self {
            Self::NameEmpty => "nameEmpty".to_string(),
            Self::NameDuplicate => "nameDuplicate".to_string(),
            Self::HeaderNameInvalid(row) => format!("headerNameInvalid:{row}"),
            Self::HeaderValueInvalid(row) => format!("headerValueInvalid:{row}"),
            Self::HeaderDuplicate(row) => format!("headerDuplicate:{row}"),
            Self::HeaderForbidden(row) => format!("headerForbidden:{row}"),
        }
    }
}

/// 模板库文件状态
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplatesState {
    /// 文件不存在：空库
    Missing,
    Loaded(Vec<PiHeaderTemplate>),
    /// 内容损坏或未来 schema：拒绝当作空库覆盖
    Broken(String),
}

/// 模板库路径：K Switch 数据目录
pub fn templates_path() -> PathBuf {
    crate::config::get_app_config_dir().join(TEMPLATES_FILE_NAME)
}

/// 读模板库。损坏或未来 schema 返回 `Broken`，调用方必须拒绝写入。
pub fn load_templates(path: &Path) -> Result<TemplatesState, AppError> {
    if !path.exists() {
        return Ok(TemplatesState::Missing);
    }
    let raw = std::fs::read_to_string(path).map_err(|e| AppError::io(path, e))?;
    if raw.trim().is_empty() {
        return Ok(TemplatesState::Missing);
    }
    let doc: TemplatesDocument = match serde_json::from_str(&raw) {
        Ok(doc) => doc,
        Err(e) => return Ok(TemplatesState::Broken(format!("无法解析模板库: {e}"))),
    };
    if doc.schema_version > SCHEMA_VERSION {
        return Ok(TemplatesState::Broken(format!(
            "模板库版本 {} 高于当前支持的 {}",
            doc.schema_version, SCHEMA_VERSION
        )));
    }
    Ok(TemplatesState::Loaded(doc.templates))
}

/// 覆盖写模板库（原子写）。拒绝在损坏文件上写入。
pub fn save_templates(path: &Path, templates: &[PiHeaderTemplate]) -> Result<(), AppError> {
    if let TemplatesState::Broken(reason) = load_templates(path)? {
        return Err(AppError::Config(reason));
    }
    let doc = TemplatesDocument {
        schema_version: SCHEMA_VERSION,
        templates: templates.to_vec(),
    };
    let json =
        serde_json::to_string_pretty(&doc).map_err(|e| AppError::JsonSerialize { source: e })?;
    atomic_write(path, json.as_bytes())
}

/// HTTP 头名是否为合法字段名（RFC 7230 token）
pub fn is_valid_header_name(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                )
        })
}

/// 值中是否含非法控制字符（含 CR/LF）
fn has_control_chars(value: &str) -> bool {
    value
        .chars()
        .any(|c| c == '\r' || c == '\n' || (c.is_control() && c != '\t'))
}

/// 值是否含命令形态或动态占位符/引用
fn has_dynamic_or_command(value: &str) -> bool {
    let trimmed = value.trim_start();
    trimmed.starts_with('!') || value.contains("{{") || value.contains("}}") || value.contains("${")
}

fn is_forbidden_header(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    FORBIDDEN_CREDENTIAL_HEADERS.contains(&lower.as_str())
        || FORBIDDEN_TRANSPORT_HEADERS.contains(&lower.as_str())
}

/// 校验单个模板；`existing` 是库中其他模板名，用于大小写不敏感判重。
pub fn validate_template(
    template: &PiHeaderTemplate,
    existing_names: &[String],
) -> Result<(), TemplateIssue> {
    let name = template.name.trim();
    if name.is_empty() {
        return Err(TemplateIssue::NameEmpty);
    }
    let lower = name.to_lowercase();
    if existing_names
        .iter()
        .any(|other| other.trim().to_lowercase() == lower)
    {
        return Err(TemplateIssue::NameDuplicate);
    }
    let mut seen: Vec<String> = Vec::with_capacity(template.headers.len());
    for (index, (header, value)) in template.headers.iter().enumerate() {
        let row = index + 1;
        if !is_valid_header_name(header) {
            return Err(TemplateIssue::HeaderNameInvalid(row));
        }
        if has_control_chars(value) || has_dynamic_or_command(value) {
            return Err(TemplateIssue::HeaderValueInvalid(row));
        }
        if is_forbidden_header(header) {
            return Err(TemplateIssue::HeaderForbidden(row));
        }
        let header_lower = header.to_ascii_lowercase();
        if seen.contains(&header_lower) {
            return Err(TemplateIssue::HeaderDuplicate(row));
        }
        seen.push(header_lower);
    }
    Ok(())
}

/// 解析整段粘贴的请求头文本。
///
/// 只按首个冒号切分，值中的后续冒号保留；忽略空行与 `#` 注释行；
/// 无冒号的非空非注释行按行号报错，不静默丢弃。
pub fn parse_pasted_headers(text: &str) -> Result<Vec<(String, String)>, TemplateIssue> {
    let mut rows = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let row = index + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err(TemplateIssue::HeaderNameInvalid(row));
        };
        let name = name.trim().to_string();
        let value = value.trim().to_string();
        if name.is_empty() {
            return Err(TemplateIssue::HeaderNameInvalid(row));
        }
        rows.push((name, value));
    }
    Ok(rows)
}

/// 复制内置模板为自定义模板：生成不冲突的名称
pub fn unique_copy_name(base: &str, existing_names: &[String]) -> String {
    let taken: Vec<String> = existing_names
        .iter()
        .map(|name| name.trim().to_lowercase())
        .collect();
    let first = format!("{base} (copy)");
    if !taken.contains(&first.to_lowercase()) {
        return first;
    }
    let mut index = 2;
    loop {
        let candidate = format!("{base} (copy {index})");
        if !taken.contains(&candidate.to_lowercase()) {
            return candidate;
        }
        index += 1;
    }
}

/// 插入或更新模板（按原名称定位），返回更新后的库。
pub fn upsert_template(
    templates: &[PiHeaderTemplate],
    original_name: Option<&str>,
    template: PiHeaderTemplate,
) -> Result<Vec<PiHeaderTemplate>, TemplateIssue> {
    let others: Vec<String> = templates
        .iter()
        .filter(|item| Some(item.name.as_str()) != original_name)
        .map(|item| item.name.clone())
        .collect();
    validate_template(&template, &others)?;
    let mut next = Vec::with_capacity(templates.len() + 1);
    let mut replaced = false;
    for item in templates {
        if Some(item.name.as_str()) == original_name {
            next.push(template.clone());
            replaced = true;
        } else {
            next.push(item.clone());
        }
    }
    if !replaced {
        next.push(template);
    }
    Ok(next)
}

/// 删除模板；不存在时原样返回。
pub fn remove_template(templates: &[PiHeaderTemplate], name: &str) -> Vec<PiHeaderTemplate> {
    templates
        .iter()
        .filter(|item| item.name != name)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn template(name: &str, headers: &[(&str, &str)]) -> PiHeaderTemplate {
        PiHeaderTemplate {
            name: name.to_string(),
            headers: headers
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    #[test]
    fn accepts_valid_static_template() {
        let value = template(
            "Codex",
            &[
                ("User-Agent", "codex_cli_rs/1.2.4"),
                ("Accept", "application/json, text/event-stream"),
            ],
        );
        assert_eq!(validate_template(&value, &[]), Ok(()));
    }

    #[test]
    fn rejects_empty_and_duplicate_names() {
        let value = template("  ", &[("Accept", "a")]);
        assert_eq!(
            validate_template(&value, &[]),
            Err(TemplateIssue::NameEmpty)
        );
        let value = template("Relay", &[("Accept", "a")]);
        assert_eq!(
            validate_template(&value, &["relay".to_string()]),
            Err(TemplateIssue::NameDuplicate)
        );
    }

    #[test]
    fn rejects_forbidden_and_dynamic_headers() {
        for header in [
            "Authorization",
            "x-api-key",
            "Cookie",
            "Host",
            "Content-Length",
        ] {
            let value = template("T", &[(header, "v")]);
            assert_eq!(
                validate_template(&value, &[]),
                Err(TemplateIssue::HeaderForbidden(1)),
                "{header} should be forbidden"
            );
        }
        for value_text in ["!echo secret", "{{session_id}}", "${HOME}"] {
            let value = template("T", &[("X-Trace", value_text)]);
            assert_eq!(
                validate_template(&value, &[]),
                Err(TemplateIssue::HeaderValueInvalid(1)),
                "{value_text} should be rejected"
            );
        }
    }

    #[test]
    fn rejects_control_chars_without_echoing_value() {
        let value = template("T", &[("X-Secret", "line\nbreak")]);
        let issue = validate_template(&value, &[]).unwrap_err();
        assert_eq!(issue.code(), "headerValueInvalid:1");
        assert!(!issue.code().contains("line"));
    }

    #[test]
    fn parses_paste_with_colons_comments_and_blank_lines() {
        let rows =
            parse_pasted_headers("# comment\nUser-Agent: a:b:c\n\n  Accept : application/json \n")
                .unwrap();
        assert_eq!(
            rows,
            vec![
                ("User-Agent".to_string(), "a:b:c".to_string()),
                ("Accept".to_string(), "application/json".to_string()),
            ]
        );
    }

    #[test]
    fn reports_line_number_for_missing_colon() {
        let issue = parse_pasted_headers("Accept: ok\nbroken line").unwrap_err();
        assert_eq!(issue.code(), "headerNameInvalid:2");
    }

    #[test]
    fn generates_unique_copy_names() {
        let existing = vec!["Codex (copy)".to_string()];
        assert_eq!(unique_copy_name("Codex", &existing), "Codex (copy 2)");
        assert_eq!(unique_copy_name("Claude Code", &[]), "Claude Code (copy)");
    }

    #[test]
    fn upsert_replaces_by_original_name_and_validates() {
        let existing = vec![template("A", &[("Accept", "x")])];
        let updated = upsert_template(
            &existing,
            Some("A"),
            template("B", &[("Accept", "application/json")]),
        )
        .unwrap();
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].name, "B");
        assert!(upsert_template(&existing, None, template("a", &[("Accept", "y")])).is_err());
    }

    #[test]
    fn persists_and_reloads_templates() {
        let dir = std::env::temp_dir().join(format!("pi-hdr-{}", std::process::id()));
        let path = dir.join(TEMPLATES_FILE_NAME);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load_templates(&path).unwrap(), TemplatesState::Missing);
        let list = vec![template("A", &[("Accept", "x")])];
        save_templates(&path, &list).unwrap();
        assert_eq!(load_templates(&path).unwrap(), TemplatesState::Loaded(list));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_to_treat_corrupt_or_future_file_as_empty() {
        let dir = std::env::temp_dir().join(format!("pi-hdr-corrupt-{}", std::process::id()));
        let path = dir.join(TEMPLATES_FILE_NAME);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "{not json").unwrap();
        assert!(matches!(
            load_templates(&path).unwrap(),
            TemplatesState::Broken(_)
        ));
        assert!(save_templates(&path, &[]).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{not json");

        std::fs::write(&path, r#"{"schemaVersion":99,"templates":[]}"#).unwrap();
        assert!(matches!(
            load_templates(&path).unwrap(),
            TemplatesState::Broken(_)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
