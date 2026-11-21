use serde_json::Value;

use crate::app_config::AppType;
use crate::error::AppError;

#[cfg(feature = "test-hooks")]
use std::sync::{Mutex, OnceLock};

#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommonConfigTransactionFault {
    AfterLiveWrite,
    MigrationSaveProvider,
}

#[cfg(feature = "test-hooks")]
static COMMON_CONFIG_TRANSACTION_FAULTS: OnceLock<Mutex<Vec<CommonConfigTransactionFault>>> =
    OnceLock::new();

#[cfg(feature = "test-hooks")]
pub fn configure_common_config_transaction_faults_for_test(
    faults: &[CommonConfigTransactionFault],
) {
    let configured = COMMON_CONFIG_TRANSACTION_FAULTS.get_or_init(|| Mutex::new(Vec::new()));
    *configured
        .lock()
        .expect("common-config transaction fault lock poisoned") = faults.to_vec();
}

#[cfg(feature = "test-hooks")]
pub(super) fn inject_common_config_transaction_fault(
    fault: CommonConfigTransactionFault,
) -> Result<(), AppError> {
    let configured = COMMON_CONFIG_TRANSACTION_FAULTS.get_or_init(|| Mutex::new(Vec::new()));
    let mut configured = configured
        .lock()
        .expect("common-config transaction fault lock poisoned");
    if let Some(index) = configured.iter().position(|candidate| *candidate == fault) {
        configured.remove(index);
        return Err(AppError::Message(
            "Injected common-config transaction failure".to_string(),
        ));
    }
    Ok(())
}

#[cfg(not(feature = "test-hooks"))]
pub(super) fn inject_common_config_transaction_fault() -> Result<(), AppError> {
    Ok(())
}

const CLAUDE_MODEL_FIELDS: &[&str] = &[
    "ANTHROPIC_MODEL",
    "ANTHROPIC_REASONING_MODEL",
    "ANTHROPIC_DEFAULT_FABLE_MODEL",
    "ANTHROPIC_DEFAULT_FABLE_MODEL_NAME",
    "ANTHROPIC_DEFAULT_OPUS_MODEL",
    "ANTHROPIC_DEFAULT_OPUS_MODEL_NAME",
    "ANTHROPIC_DEFAULT_SONNET_MODEL",
    "ANTHROPIC_DEFAULT_SONNET_MODEL_NAME",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL_NAME",
];

const CODEX_RUNTIME_MODEL_FIELDS: &[&str] = &[
    "model",
    "model_reasoning_effort",
    "model_reasoning_summary",
    "model_verbosity",
    "reasoning_effort",
    "reasoning_summary",
    "verbosity",
];

/// 只拒绝硬性错误：语法无效、写入服务商路由路径、直接嵌入私钥材料。
/// 「名字像密钥」一律降为警告，由界面让用户确认后保存。
fn reject_blocking_issues(app_type: &AppType, content: &str) -> Result<(), AppError> {
    reject_blocking_issues_with_kind(app_type, content, "global")
}

/// 按档案类型校验：全局档案用现有规则（routing 越界硬拒）；
/// 服务商档案只排身份字段（base_url/env_key/wire_api 等硬拒）。
fn reject_blocking_issues_with_kind(
    app_type: &AppType,
    content: &str,
    kind: &str,
) -> Result<(), AppError> {
    if kind == "provider" {
        return reject_provider_identity_fields(app_type, content);
    }
    let outcome = crate::common_config_validation::classify_common_config(app_type, content)
        .map_err(|error| AppError::InvalidInput(error.to_string()))?;
    if let Some(issue) = outcome.errors.first() {
        return Err(AppError::InvalidInput(format!(
            "字段 {path} 属于服务商路由配置（Codex 应在 [model_providers.<id>] 内、Claude/Gemini 应在服务商 env 端点中）。\n通用配置档案只接收跨服务商共享的设置，请把 {path} 移回对应服务商的路由配置面板后再保存。",
            path = issue.path
        )));
    }
    Ok(())
}

/// 服务商通用档案：只排身份字段（base_url/env_key/wire_api/requires_openai_auth/
/// experimental_bearer_token/name/model_provider/model_providers），其余任意键允许。
fn reject_provider_identity_fields(app_type: &AppType, content: &str) -> Result<(), AppError> {
    if *app_type != AppType::Codex {
        return Err(AppError::InvalidInput(
            "服务商通用档案仅支持 Codex".to_string(),
        ));
    }
    if content.trim().is_empty() {
        return Ok(());
    }
    let value = content
        .parse::<toml::Value>()
        .map_err(|_| AppError::InvalidInput("Invalid Codex provider-common TOML".to_string()))?;
    let Some(table) = value.as_table() else {
        return Err(AppError::InvalidInput(
            "服务商通用档案必须是 TOML 表".to_string(),
        ));
    };
    for key in table.keys() {
        if crate::layered_config::is_codex_provider_identity_field(key) {
            return Err(AppError::InvalidInput(format!(
                "字段 {key} 是服务商身份字段，不属于服务商通用配置。\n请把它放在供应商的路由配置面板（[model_providers.<id>] 表）中。",
            )));
        }
    }
    Ok(())
}

/// 按档案类型校验内容。kind="provider" 时只排身份字段。
pub(super) fn validate_common_config_profile_content_with_kind(
    app_type: &AppType,
    content: &str,
    kind: &str,
) -> Result<(), AppError> {
    if kind == "provider" {
        return reject_provider_identity_fields(app_type, content);
    }
    match app_type {
        AppType::Claude | AppType::Gemini => {
            let value: Value = serde_json::from_str(content).map_err(|_| {
                let format_name = if matches!(app_type, AppType::Claude) {
                    "Claude"
                } else {
                    "Gemini"
                };
                AppError::InvalidInput(format!(
                    "Invalid {format_name} common-config JSON at the supplied profile"
                ))
            })?;
            if !value.is_object() {
                return Err(AppError::InvalidInput(format!(
                    "{} common-config profile must be a JSON object",
                    if matches!(app_type, AppType::Claude) {
                        "Claude"
                    } else {
                        "Gemini"
                    }
                )));
            }
            if matches!(app_type, AppType::Gemini) {
                validate_gemini_profile_shape(&value)?;
            }
            reject_blocking_issues(app_type, content)?;
            Ok(())
        }
        AppType::Codex => {
            if content.trim().is_empty() {
                return Ok(());
            }
            let value = content.parse::<toml::Value>().map_err(|_| {
                AppError::InvalidInput(
                    "Invalid Codex common-config TOML at the supplied profile".to_string(),
                )
            })?;
            let value = serde_json::to_value(value).map_err(|_| {
                AppError::InvalidInput(
                    "Invalid Codex common-config TOML at the supplied profile".to_string(),
                )
            })?;
            let _ = value;
            reject_blocking_issues(app_type, content)?;
            Ok(())
        }
        _ => Err(AppError::InvalidInput(
            "Common-config profiles are not available for this application".to_string(),
        )),
    }
}

fn validate_gemini_profile_shape(value: &Value) -> Result<(), AppError> {
    let Some(object) = value.as_object() else {
        return Err(AppError::InvalidInput(
            "Gemini common-config profile must be a JSON object".to_string(),
        ));
    };
    for (key, child) in object {
        let path = key.clone();
        if key.is_empty()
            || !key
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            return Err(AppError::InvalidInput(format!(
                "Gemini common-config profile contains an invalid field path: {path}"
            )));
        }
        if !child.is_string() {
            return Err(AppError::InvalidInput(format!(
                "Gemini common-config profile field must be a string: {path}"
            )));
        }
    }
    Ok(())
}

pub(super) fn sanitize_extracted_json_common_config(app_type: &AppType, value: &Value) -> Value {
    let mut sanitized = value.clone();
    strip_extracted_json_fields(app_type, &mut sanitized, "");
    sanitized
}

pub(super) fn sanitize_extracted_codex_common_config(content: &str) -> Result<String, AppError> {
    if content.trim().is_empty() {
        return Ok(String::new());
    }

    let mut value = content
        .parse::<toml::Value>()
        .map_err(|_| AppError::InvalidInput("Invalid Codex configuration TOML".to_string()))?;
    strip_extracted_toml_fields(&mut value, "");
    toml::to_string_pretty(&value)
        .map(|content| content.trim().to_string())
        .map_err(|_| AppError::InvalidInput("Invalid Codex configuration TOML".to_string()))
}

pub(crate) fn sanitize_legacy_common_config_content(
    app_type: &AppType,
    content: &str,
) -> Result<(String, Vec<String>), AppError> {
    match app_type {
        AppType::Claude | AppType::Gemini => {
            let mut value: Value = serde_json::from_str(content).map_err(|_| {
                AppError::InvalidInput(format!(
                    "Invalid {} legacy common-config JSON",
                    app_type.as_str()
                ))
            })?;
            if !value.is_object() {
                return Err(AppError::InvalidInput(format!(
                    "{} legacy common-config must be a JSON object",
                    app_type.as_str()
                )));
            }
            let mut forbidden_paths = Vec::new();
            strip_forbidden_json_fields(app_type, &mut value, "", &mut forbidden_paths);
            let content = serde_json::to_string_pretty(&value)
                .map_err(|_| AppError::InvalidInput("Invalid legacy common config".to_string()))?;
            Ok((content, forbidden_paths))
        }
        AppType::Codex => {
            if content.trim().is_empty() {
                return Ok((String::new(), Vec::new()));
            }
            let mut value = content.parse::<toml::Value>().map_err(|_| {
                AppError::InvalidInput("Invalid Codex legacy common-config TOML".to_string())
            })?;
            let mut forbidden_paths = Vec::new();
            strip_forbidden_toml_fields(&mut value, "", &mut forbidden_paths);
            let content = toml::to_string_pretty(&value)
                .map(|content| content.trim().to_string())
                .map_err(|_| {
                    AppError::InvalidInput("Invalid Codex legacy common-config TOML".to_string())
                })?;
            Ok((content, forbidden_paths))
        }
        _ => Err(AppError::InvalidInput(
            "Common-config profiles are not available for this application".to_string(),
        )),
    }
}

pub(crate) fn common_config_content_has_fields(app_type: &AppType, content: &str) -> bool {
    match app_type {
        AppType::Codex => content
            .parse::<toml::Value>()
            .ok()
            .and_then(|value| value.as_table().map(|table| !table.is_empty()))
            .unwrap_or(false),
        AppType::Claude | AppType::Gemini => serde_json::from_str::<Value>(content)
            .ok()
            .and_then(|value| value.as_object().map(|object| !object.is_empty()))
            .unwrap_or(false),
        _ => false,
    }
}

pub(crate) fn materialize_legacy_forbidden_fields(
    app_type: &AppType,
    provider_settings: &Value,
    content: &str,
) -> Result<Value, AppError> {
    match app_type {
        AppType::Claude | AppType::Gemini => {
            let source: Value = serde_json::from_str(content).map_err(|_| {
                AppError::InvalidInput(format!(
                    "Invalid {} legacy common-config JSON",
                    app_type.as_str()
                ))
            })?;
            if !source.is_object() {
                return Err(AppError::InvalidInput(format!(
                    "{} legacy common-config must be a JSON object",
                    app_type.as_str()
                )));
            }

            let mut fields = Vec::new();
            collect_forbidden_json_values(app_type, &source, "", &mut Vec::new(), &mut fields);
            let mut result = provider_settings.clone();
            let target = if matches!(app_type, AppType::Gemini) {
                let object = result.as_object_mut().ok_or_else(|| {
                    AppError::InvalidInput("Gemini provider settings must be an object".to_string())
                })?;
                object
                    .entry("env".to_string())
                    .or_insert_with(|| Value::Object(Default::default()))
            } else {
                &mut result
            };
            if !target.is_object() {
                return Err(AppError::InvalidInput(format!(
                    "{} provider common-config target must be an object",
                    app_type.as_str()
                )));
            }
            for field in fields {
                set_json_key_path(target, &field.path, field.value)?;
            }
            Ok(result)
        }
        AppType::Codex => {
            let source = content.parse::<toml::Value>().map_err(|_| {
                AppError::InvalidInput("Invalid Codex legacy common-config TOML".to_string())
            })?;
            let mut fields = Vec::new();
            collect_forbidden_toml_values(&source, "", &mut Vec::new(), &mut fields);

            let mut result = provider_settings.clone();
            let config = result.get("config").and_then(Value::as_str).unwrap_or("");
            let mut target = if config.trim().is_empty() {
                toml::Value::Table(Default::default())
            } else {
                config.parse::<toml::Value>().map_err(|_| {
                    AppError::InvalidInput("Invalid Codex provider configuration TOML".to_string())
                })?
            };
            for field in fields {
                set_toml_key_path(&mut target, &field.path, field.value)?;
            }
            let config = toml::to_string_pretty(&target).map_err(|_| {
                AppError::InvalidInput("Invalid Codex provider configuration TOML".to_string())
            })?;
            let object = result.as_object_mut().ok_or_else(|| {
                AppError::InvalidInput("Codex provider settings must be an object".to_string())
            })?;
            object.insert("config".to_string(), Value::String(config));
            Ok(result)
        }
        _ => Err(AppError::InvalidInput(
            "Common-config profiles are not available for this application".to_string(),
        )),
    }
}

struct LegacyJsonField {
    path: Vec<String>,
    value: Value,
}

fn collect_forbidden_json_values(
    app_type: &AppType,
    value: &Value,
    parent: &str,
    path: &mut Vec<String>,
    fields: &mut Vec<LegacyJsonField>,
) -> bool {
    match value {
        Value::Object(object) => {
            let mut found = false;
            for (key, child) in object {
                let child_parent = if parent.is_empty() {
                    key.clone()
                } else {
                    format!("{parent}.{key}")
                };
                path.push(key.clone());
                if is_forbidden_field(app_type, parent, key, child) {
                    fields.push(LegacyJsonField {
                        path: path.clone(),
                        value: child.clone(),
                    });
                    found = true;
                } else {
                    let before = fields.len();
                    let child_found =
                        collect_forbidden_json_values(app_type, child, &child_parent, path, fields);
                    if child.is_array() && child_found {
                        fields.truncate(before);
                        fields.push(LegacyJsonField {
                            path: path.clone(),
                            value: child.clone(),
                        });
                    }
                    found |= child_found;
                }
                path.pop();
            }
            found
        }
        Value::Array(array) => {
            let mut found = false;
            for (index, child) in array.iter().enumerate() {
                path.push(format!("[{index}]"));
                found |= collect_forbidden_json_values(
                    app_type,
                    child,
                    &format!("{parent}[{index}]"),
                    path,
                    fields,
                );
                path.pop();
            }
            found
        }
        _ => false,
    }
}

fn set_json_key_path(target: &mut Value, path: &[String], value: Value) -> Result<(), AppError> {
    let Some((key, remaining)) = path.split_first() else {
        return Ok(());
    };
    let object = target.as_object_mut().ok_or_else(|| {
        AppError::InvalidInput("Legacy common-config path is not an object".to_string())
    })?;
    if remaining.is_empty() {
        object.insert(key.clone(), value);
        return Ok(());
    }
    let child = object
        .entry(key.clone())
        .or_insert_with(|| Value::Object(Default::default()));
    if !child.is_object() {
        *child = Value::Object(Default::default());
    }
    set_json_key_path(child, remaining, value)
}

struct LegacyTomlField {
    path: Vec<String>,
    value: toml::Value,
}

fn collect_forbidden_toml_values(
    value: &toml::Value,
    parent: &str,
    path: &mut Vec<String>,
    fields: &mut Vec<LegacyTomlField>,
) -> bool {
    match value {
        toml::Value::Table(table) => {
            let mut found = false;
            for (key, child) in table {
                let child_parent = if parent.is_empty() {
                    key.clone()
                } else {
                    format!("{parent}.{key}")
                };
                path.push(key.clone());
                let child_json = serde_json::to_value(child).unwrap_or(Value::Null);
                if is_forbidden_field(&AppType::Codex, parent, key, &child_json) {
                    fields.push(LegacyTomlField {
                        path: path.clone(),
                        value: child.clone(),
                    });
                    found = true;
                } else {
                    let before = fields.len();
                    let child_found =
                        collect_forbidden_toml_values(child, &child_parent, path, fields);
                    if matches!(child, toml::Value::Array(_)) && child_found {
                        fields.truncate(before);
                        fields.push(LegacyTomlField {
                            path: path.clone(),
                            value: child.clone(),
                        });
                    }
                    found |= child_found;
                }
                path.pop();
            }
            found
        }
        toml::Value::Array(array) => {
            let mut found = false;
            for (index, child) in array.iter().enumerate() {
                path.push(format!("[{index}]"));
                found |= collect_forbidden_toml_values(
                    child,
                    &format!("{parent}[{index}]"),
                    path,
                    fields,
                );
                path.pop();
            }
            found
        }
        _ => false,
    }
}

fn set_toml_key_path(
    target: &mut toml::Value,
    path: &[String],
    value: toml::Value,
) -> Result<(), AppError> {
    let Some((key, remaining)) = path.split_first() else {
        return Ok(());
    };
    let table = target.as_table_mut().ok_or_else(|| {
        AppError::InvalidInput("Legacy Codex common-config path is not a table".to_string())
    })?;
    if remaining.is_empty() {
        if let Some(existing) = table.get_mut(key) {
            merge_toml_value(existing, value);
        } else {
            table.insert(key.clone(), value);
        }
        return Ok(());
    }
    let child = table
        .entry(key.clone())
        .or_insert_with(|| toml::Value::Table(Default::default()));
    if !child.is_table() {
        *child = toml::Value::Table(Default::default());
    }
    set_toml_key_path(child, remaining, value)
}

fn merge_toml_value(target: &mut toml::Value, source: toml::Value) {
    match (target, source) {
        (toml::Value::Table(target), toml::Value::Table(source)) => {
            for (key, value) in source {
                if let Some(existing) = target.get_mut(&key) {
                    merge_toml_value(existing, value);
                } else {
                    target.insert(key, value);
                }
            }
        }
        (target, source) => *target = source,
    }
}

fn strip_forbidden_json_fields(
    app_type: &AppType,
    value: &mut Value,
    parent: &str,
    forbidden_paths: &mut Vec<String>,
) {
    match value {
        Value::Object(object) => {
            let keys: Vec<String> = object.keys().cloned().collect();
            for key in keys {
                let path = if parent.is_empty() {
                    key.clone()
                } else {
                    format!("{parent}.{key}")
                };
                let should_remove = object
                    .get(&key)
                    .is_some_and(|child| is_forbidden_field(app_type, parent, &key, child));
                if should_remove {
                    forbidden_paths.push(path);
                    object.remove(&key);
                } else if let Some(child) = object.get_mut(&key) {
                    let remove_array = child.is_array();
                    let previous_path_count = forbidden_paths.len();
                    strip_forbidden_json_fields(app_type, child, &path, forbidden_paths);
                    if remove_array && forbidden_paths.len() > previous_path_count {
                        object.remove(&key);
                    }
                }
            }
        }
        Value::Array(array) => {
            for (index, child) in array.iter_mut().enumerate() {
                strip_forbidden_json_fields(
                    app_type,
                    child,
                    &format!("{parent}[{index}]"),
                    forbidden_paths,
                );
            }
        }
        _ => {}
    }
}

fn strip_forbidden_toml_fields(
    value: &mut toml::Value,
    parent: &str,
    forbidden_paths: &mut Vec<String>,
) {
    match value {
        toml::Value::Table(table) => {
            let keys: Vec<String> = table.keys().cloned().collect();
            for key in keys {
                let path = if parent.is_empty() {
                    key.clone()
                } else {
                    format!("{parent}.{key}")
                };
                let should_remove = table.get(&key).is_some_and(|child| {
                    let child = serde_json::to_value(child).unwrap_or(Value::Null);
                    is_forbidden_field(&AppType::Codex, parent, &key, &child)
                });
                if should_remove {
                    forbidden_paths.push(path);
                    table.remove(&key);
                } else if let Some(child) = table.get_mut(&key) {
                    let remove_array = matches!(child, toml::Value::Array(_));
                    let previous_path_count = forbidden_paths.len();
                    strip_forbidden_toml_fields(child, &path, forbidden_paths);
                    if remove_array && forbidden_paths.len() > previous_path_count {
                        table.remove(&key);
                    }
                }
            }
        }
        toml::Value::Array(array) => {
            for (index, child) in array.iter_mut().enumerate() {
                strip_forbidden_toml_fields(child, &format!("{parent}[{index}]"), forbidden_paths);
            }
        }
        _ => {}
    }
}

fn strip_extracted_json_fields(app_type: &AppType, value: &mut Value, parent: &str) {
    match value {
        Value::Object(object) => {
            let keys: Vec<String> = object.keys().cloned().collect();
            for key in keys {
                let path = if parent.is_empty() {
                    key.clone()
                } else {
                    format!("{parent}.{key}")
                };
                let should_remove = object.get(&key).is_some_and(|child| {
                    is_runtime_model_field(app_type, parent, &key)
                        || is_forbidden_field(app_type, parent, &key, child)
                });
                if should_remove {
                    object.remove(&key);
                } else if let Some(child) = object.get_mut(&key) {
                    strip_extracted_json_fields(app_type, child, &path);
                }
            }
        }
        Value::Array(array) => {
            for (index, child) in array.iter_mut().enumerate() {
                strip_extracted_json_fields(app_type, child, &format!("{parent}[{index}]"));
            }
        }
        _ => {}
    }
}

fn strip_extracted_toml_fields(value: &mut toml::Value, parent: &str) {
    match value {
        toml::Value::Table(table) => {
            let keys: Vec<String> = table.keys().cloned().collect();
            for key in keys {
                let path = if parent.is_empty() {
                    key.clone()
                } else {
                    format!("{parent}.{key}")
                };
                let should_remove = table.get(&key).is_some_and(|child| {
                    let child = serde_json::to_value(child).unwrap_or(Value::Null);
                    is_runtime_model_field(&AppType::Codex, parent, &key)
                        || is_forbidden_field(&AppType::Codex, parent, &key, &child)
                });
                if should_remove {
                    table.remove(&key);
                } else if let Some(child) = table.get_mut(&key) {
                    strip_extracted_toml_fields(child, &path);
                }
            }
        }
        toml::Value::Array(array) => {
            for (index, child) in array.iter_mut().enumerate() {
                strip_extracted_toml_fields(child, &format!("{parent}[{index}]"));
            }
        }
        _ => {}
    }
}

fn is_runtime_model_field(app_type: &AppType, parent: &str, key: &str) -> bool {
    match app_type {
        AppType::Claude => parent == "env" && CLAUDE_MODEL_FIELDS.contains(&key),
        AppType::Codex => {
            parent.is_empty() && CODEX_RUNTIME_MODEL_FIELDS.contains(&normalize_key(key).as_str())
        }
        AppType::Gemini => parent.is_empty() && key == "GEMINI_MODEL",
        _ => false,
    }
}

fn is_forbidden_field(app_type: &AppType, parent: &str, key: &str, value: &Value) -> bool {
    if value
        .as_str()
        .is_some_and(|text| text.contains("-----BEGIN ") && text.contains("PRIVATE KEY-----"))
    {
        return true;
    }

    if is_runtime_model_field(app_type, parent, key) {
        return false;
    }

    let normalized = normalize_key(key);
    if normalized.ends_with("_tokens") && value.is_number() {
        return false;
    }

    normalized.contains("credential")
        || normalized.contains("password")
        || normalized.contains("passphrase")
        || normalized.contains("secret")
        || normalized.contains("private_key")
        || normalized.contains("api_key")
        || normalized.contains("auth_key")
        || normalized == "token"
        || normalized.starts_with("token_")
        || normalized.ends_with("_token")
        || normalized.contains("_token_")
        || normalized == "authorization"
        || normalized.contains("base_url")
        || normalized == "url"
        || normalized.starts_with("url_")
        || normalized.ends_with("_url")
        || normalized.contains("endpoint")
        || normalized.contains("provider")
        || (matches!(app_type, AppType::Codex)
            && matches!(normalized.as_str(), "model_catalog" | "model_catalog_json"))
}

fn normalize_key(key: &str) -> String {
    let mut normalized = String::with_capacity(key.len());
    let mut previous_was_lower_or_digit = false;
    let mut previous_was_separator = true;
    for character in key.chars() {
        if character.is_ascii_alphanumeric() {
            if character.is_ascii_uppercase()
                && previous_was_lower_or_digit
                && !previous_was_separator
            {
                normalized.push('_');
            }
            normalized.push(character.to_ascii_lowercase());
            previous_was_lower_or_digit =
                character.is_ascii_lowercase() || character.is_ascii_digit();
            previous_was_separator = false;
        } else if !previous_was_separator && !normalized.is_empty() {
            normalized.push('_');
            previous_was_lower_or_digit = false;
            previous_was_separator = true;
        }
    }
    normalized.trim_matches('_').to_string()
}
