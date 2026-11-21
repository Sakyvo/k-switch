// unused imports removed
use std::path::PathBuf;

use crate::config::{
    atomic_write, delete_file, get_home_dir, sanitize_provider_name, write_json_file,
    write_text_file,
};
use crate::error::AppError;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
#[cfg(feature = "test-hooks")]
use std::sync::{Mutex, OnceLock};
use toml_edit::DocumentMut;

pub const CC_SWITCH_CODEX_MODEL_PROVIDER_ID: &str = "ccswitch";
pub use crate::identity::CODEX_MODEL_CATALOG_FILENAME as CC_SWITCH_LITE_CODEX_MODEL_CATALOG_FILENAME;

#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodexAtomicWriteFault {
    AuthWrite,
    CatalogWrite,
    ConfigWrite,
    AuthRollback,
}

#[cfg(feature = "test-hooks")]
static CODEX_ATOMIC_WRITE_FAULTS: OnceLock<Mutex<Vec<CodexAtomicWriteFault>>> = OnceLock::new();

#[cfg(feature = "test-hooks")]
pub fn configure_codex_atomic_write_faults_for_test(faults: &[CodexAtomicWriteFault]) {
    let configured = CODEX_ATOMIC_WRITE_FAULTS.get_or_init(|| Mutex::new(Vec::new()));
    *configured.lock().expect("Codex write fault lock poisoned") = faults.to_vec();
}

#[cfg(feature = "test-hooks")]
fn inject_codex_atomic_write_fault(fault: CodexAtomicWriteFault) -> Result<(), AppError> {
    let configured = CODEX_ATOMIC_WRITE_FAULTS.get_or_init(|| Mutex::new(Vec::new()));
    let mut configured = configured.lock().expect("Codex write fault lock poisoned");
    if let Some(index) = configured.iter().position(|candidate| *candidate == fault) {
        configured.remove(index);
        let target = match fault {
            CodexAtomicWriteFault::AuthWrite => "auth",
            CodexAtomicWriteFault::CatalogWrite => "catalog",
            CodexAtomicWriteFault::ConfigWrite => "config",
            CodexAtomicWriteFault::AuthRollback => "auth rollback",
        };
        return Err(AppError::IoContext {
            context: format!("Injected Codex {target} write failure"),
            source: std::io::Error::other("injected test failure"),
        });
    }
    Ok(())
}

#[cfg(not(feature = "test-hooks"))]
fn inject_codex_config_write_fault() -> Result<(), AppError> {
    Ok(())
}

#[cfg(feature = "test-hooks")]
fn inject_codex_config_write_fault() -> Result<(), AppError> {
    inject_codex_atomic_write_fault(CodexAtomicWriteFault::ConfigWrite)
}

#[cfg(not(feature = "test-hooks"))]
fn inject_codex_auth_write_fault() -> Result<(), AppError> {
    Ok(())
}

#[cfg(not(feature = "test-hooks"))]
fn inject_codex_catalog_write_fault() -> Result<(), AppError> {
    Ok(())
}

#[cfg(feature = "test-hooks")]
fn inject_codex_catalog_write_fault() -> Result<(), AppError> {
    inject_codex_atomic_write_fault(CodexAtomicWriteFault::CatalogWrite)
}

#[cfg(feature = "test-hooks")]
fn inject_codex_auth_write_fault() -> Result<(), AppError> {
    inject_codex_atomic_write_fault(CodexAtomicWriteFault::AuthWrite)
}

#[cfg(not(feature = "test-hooks"))]
fn inject_codex_auth_rollback_fault() -> Result<(), AppError> {
    Ok(())
}

#[cfg(feature = "test-hooks")]
fn inject_codex_auth_rollback_fault() -> Result<(), AppError> {
    inject_codex_atomic_write_fault(CodexAtomicWriteFault::AuthRollback)
}

fn restore_codex_file(path: &Path, previous: Option<&[u8]>) -> Result<(), AppError> {
    match previous {
        Some(bytes) => atomic_write(path, bytes),
        None if path.exists() => delete_file(path),
        None => Ok(()),
    }
}

fn rollback_codex_live_pair(
    auth_path: &Path,
    old_auth: Option<&[u8]>,
    config_path: &Path,
    old_config: Option<&[u8]>,
) -> Vec<String> {
    let mut failures = Vec::new();

    if let Err(error) =
        inject_codex_auth_rollback_fault().and_then(|()| restore_codex_file(auth_path, old_auth))
    {
        failures.push(format!("{}: {error}", auth_path.display()));
    }
    if let Err(error) = restore_codex_file(config_path, old_config) {
        failures.push(format!("{}: {error}", config_path.display()));
    }

    failures
}

fn codex_write_error(write_error: AppError, rollback_failures: Vec<String>) -> AppError {
    if rollback_failures.is_empty() {
        return write_error;
    }

    AppError::Message(format!(
        "Codex live configuration write failed: {write_error}; rollback failed: {}",
        rollback_failures.join("; ")
    ))
}

/// Reserved built-in provider IDs from OpenAI Codex's config/model-provider
/// catalog. Keep in sync with Codex `RESERVED_MODEL_PROVIDER_IDS` and legacy
/// removed provider aliases.
const CODEX_RESERVED_MODEL_PROVIDER_IDS: &[&str] = &[
    "amazon-bedrock",
    "openai",
    "ollama",
    "lmstudio",
    "oss",
    "ollama-chat",
];

/// 获取 Codex 配置目录路径
pub fn get_codex_config_dir() -> PathBuf {
    if let Some(custom) = crate::settings::get_codex_override_dir() {
        return custom;
    }

    get_home_dir().join(".codex")
}

/// 获取 Codex auth.json 路径
pub fn get_codex_auth_path() -> PathBuf {
    get_codex_config_dir().join("auth.json")
}

/// 获取 Codex config.toml 路径
pub fn get_codex_config_path() -> PathBuf {
    get_codex_config_dir().join("config.toml")
}

pub fn get_codex_model_catalog_path() -> PathBuf {
    get_codex_config_dir().join(CC_SWITCH_LITE_CODEX_MODEL_CATALOG_FILENAME)
}

/// Read the explicit third-party API key stored in a provider snapshot.
///
/// Codex's OAuth records use the same JSON object, so callers must check the
/// authentication shape separately and must never treat an OAuth token as an
/// API key.
pub fn extract_codex_auth_api_key(auth: &Value) -> Option<String> {
    auth.get("OPENAI_API_KEY")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .map(str::to_string)
}

/// Return whether an auth object contains OAuth-shaped material.
pub fn codex_auth_has_oauth_login_material(auth: &Value) -> bool {
    let Some(object) = auth.as_object() else {
        return false;
    };
    object.iter().any(|(key, value)| {
        if matches!(key.as_str(), "auth_mode" | "OPENAI_API_KEY") {
            return false;
        }
        match value {
            Value::Null => false,
            Value::String(text) => !text.trim().is_empty(),
            Value::Array(items) => !items.is_empty(),
            Value::Object(map) => !map.is_empty(),
            _ => true,
        }
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CodexMenuMappingSpec {
    display_name: String,
    model: String,
}

fn codex_menu_mapping_specs(settings: &Value) -> Vec<CodexMenuMappingSpec> {
    let Some(models) = settings
        .get("modelCatalog")
        .and_then(|catalog| catalog.get("models"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };

    let mut seen_models = HashSet::new();
    models
        .iter()
        .filter_map(|mapping| {
            let display_name = mapping
                .get("displayName")
                .or_else(|| mapping.get("display_name"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())?;
            let model = mapping
                .get("model")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())?;
            if !seen_models.insert(model.to_string()) {
                return None;
            }

            Some(CodexMenuMappingSpec {
                display_name: display_name.to_string(),
                model: model.to_string(),
            })
        })
        .collect()
}

fn codex_model_catalog_from_specs(specs: &[CodexMenuMappingSpec]) -> Value {
    let template: Value = serde_json::from_str(include_str!(
        "resources/codex_native_responses_template.json"
    ))
    .expect("bundled Codex Responses catalog template must be valid JSON");
    let models = specs
        .iter()
        .enumerate()
        .map(|(index, spec)| {
            let mut entry = template.clone();
            let object = entry
                .as_object_mut()
                .expect("bundled Codex Responses catalog template must be an object");
            object.insert("slug".to_string(), json!(spec.model));
            object.insert("display_name".to_string(), json!(spec.display_name));
            object.insert("description".to_string(), json!(spec.display_name));
            object.insert("priority".to_string(), json!(1000 + index));
            entry
        })
        .collect::<Vec<_>>();

    json!({ "models": models })
}

fn is_lite_model_catalog_pointer(pointer: &str) -> bool {
    Path::new(pointer)
        .file_name()
        .and_then(|name| name.to_str())
        == Some(CC_SWITCH_LITE_CODEX_MODEL_CATALOG_FILENAME)
}

fn codex_model_catalog_pointer(config_text: &str) -> Option<String> {
    config_text
        .parse::<DocumentMut>()
        .ok()?
        .get("model_catalog_json")
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|pointer| !pointer.is_empty())
        .map(str::to_string)
}

fn prepare_codex_model_catalog_projection(
    settings: &Value,
    config_text: &str,
    live_config_text: Option<&str>,
) -> Result<(String, Option<Value>), AppError> {
    let mut doc = config_text
        .parse::<DocumentMut>()
        .map_err(|e| AppError::Message(format!("Invalid Codex config.toml: {e}")))?;
    let target_pointer = doc
        .get("model_catalog_json")
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|pointer| !pointer.is_empty())
        .map(str::to_string);
    let live_pointer = live_config_text.and_then(codex_model_catalog_pointer);
    let target_foreign_pointer = target_pointer
        .as_deref()
        .filter(|pointer| !is_lite_model_catalog_pointer(pointer));
    let live_foreign_pointer = live_pointer
        .as_deref()
        .filter(|pointer| !is_lite_model_catalog_pointer(pointer));
    let mappings = codex_menu_mapping_specs(settings);

    if mappings.is_empty() {
        if let Some(pointer) = target_foreign_pointer.or(live_foreign_pointer) {
            doc["model_catalog_json"] = toml_edit::value(pointer);
        } else if target_pointer
            .as_deref()
            .is_some_and(is_lite_model_catalog_pointer)
        {
            doc.as_table_mut().remove("model_catalog_json");
        }
        return Ok((doc.to_string(), None));
    }

    if target_foreign_pointer.is_some() || live_foreign_pointer.is_some() {
        return Err(AppError::localized(
            "codex.catalog.foreign_pointer",
            "当前 Codex 配置正在使用外部模型目录，Lite 不会覆盖它",
            "Codex is using an external model catalog; Lite will not overwrite it",
        ));
    }

    doc["model_catalog_json"] = toml_edit::value(CC_SWITCH_LITE_CODEX_MODEL_CATALOG_FILENAME);
    Ok((
        doc.to_string(),
        Some(codex_model_catalog_from_specs(&mappings)),
    ))
}

pub(crate) fn strip_lite_model_catalog_pointer_from_settings(
    settings: &mut Value,
) -> Result<(), AppError> {
    let Some(config_text) = settings
        .get("config")
        .and_then(Value::as_str)
        .map(str::to_string)
    else {
        return Ok(());
    };
    let mut doc = config_text
        .parse::<DocumentMut>()
        .map_err(|e| AppError::Message(format!("Invalid Codex config.toml: {e}")))?;
    let owns_pointer = doc
        .get("model_catalog_json")
        .and_then(|item| item.as_str())
        .is_some_and(is_lite_model_catalog_pointer);
    if !owns_pointer {
        return Ok(());
    }

    doc.as_table_mut().remove("model_catalog_json");
    if let Some(object) = settings.as_object_mut() {
        object.insert("config".to_string(), Value::String(doc.to_string()));
    }
    Ok(())
}

/// 获取 Codex 供应商配置文件路径
#[allow(dead_code)]
pub fn get_codex_provider_paths(
    provider_id: &str,
    provider_name: Option<&str>,
) -> (PathBuf, PathBuf) {
    let base_name = provider_name
        .map(sanitize_provider_name)
        .unwrap_or_else(|| sanitize_provider_name(provider_id));

    let auth_path = get_codex_config_dir().join(format!("auth-{base_name}.json"));
    let config_path = get_codex_config_dir().join(format!("config-{base_name}.toml"));

    (auth_path, config_path)
}

/// 删除 Codex 供应商配置文件
#[allow(dead_code)]
pub fn delete_codex_provider_config(
    provider_id: &str,
    provider_name: &str,
) -> Result<(), AppError> {
    let (auth_path, config_path) = get_codex_provider_paths(provider_id, Some(provider_name));

    delete_file(&auth_path).ok();
    delete_file(&config_path).ok();

    Ok(())
}

/// 给 Codex live config 文本里每个 `[model_providers.<id>]` 段兜底补齐三键：
/// `name`（等于段名）/`wire_api`(responses)/`requires_openai_auth`(true)。
/// 不覆写已存在的键；配置里若无 model_providers 段则原样返回。
pub fn ensure_model_provider_defaults(text: &str) -> Result<String, AppError> {
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| {
        // AppError::toml 接收 toml::de::Error（serde 版本），
        // 而 toml_edit::TomlError 到 step 不同；构造等价可从 message Fallback为 AppError::Message 保持稳定行为
        AppError::Message(format!("config.toml TOML 解析失败: {e}"))
    })?;

    let Some(model_providers) = doc
        .get_mut("model_providers")
        .and_then(|item| item.as_table_like_mut())
    else {
        return Ok(text.to_string());
    };

    let mut touched = false;
    for (key, entry) in model_providers.iter_mut() {
        let Some(table) = entry.as_table_like_mut() else {
            continue;
        };
        let key_name = key.get().to_string();

        if table.get("name").is_none() {
            table.insert("name", toml_edit::value(key_name));
            touched = true;
        }
        if table.get("wire_api").is_none() {
            table.insert("wire_api", toml_edit::value("responses"));
            touched = true;
        }
        if table.get("requires_openai_auth").is_none() {
            table.insert("requires_openai_auth", toml_edit::value(true));
            touched = true;
        }
    }

    Ok(if touched {
        doc.to_string()
    } else {
        text.to_string()
    })
}

/// 原子写 Codex 的 `auth.json` 与 `config.toml`，在第二步失败时回滚第一步
pub fn write_codex_live_atomic(
    auth: &Value,
    config_text_opt: Option<&str>,
) -> Result<(), AppError> {
    let auth_path = get_codex_auth_path();
    let config_path = get_codex_config_path();

    if let Some(parent) = auth_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
    }

    // 读取旧内容用于回滚
    let old_auth = if auth_path.exists() {
        Some(fs::read(&auth_path).map_err(|e| AppError::io(&auth_path, e))?)
    } else {
        None
    };
    let old_config = if config_path.exists() {
        Some(fs::read(&config_path).map_err(|e| AppError::io(&config_path, e))?)
    } else {
        None
    };

    // 准备写入内容
    let cfg_text = match config_text_opt {
        Some(s) => s.to_string(),
        None => String::new(),
    };
    if !cfg_text.trim().is_empty() {
        toml::from_str::<toml::Table>(&cfg_text).map_err(|e| AppError::toml(&config_path, e))?;
    }

    // 第一步：写 auth.json
    if let Err(error) =
        inject_codex_auth_write_fault().and_then(|()| write_json_file(&auth_path, auth))
    {
        let rollback_failures = rollback_codex_live_pair(
            &auth_path,
            old_auth.as_deref(),
            &config_path,
            old_config.as_deref(),
        );
        return Err(codex_write_error(error, rollback_failures));
    }

    // 第二步：写 config.toml（失败则回滚 auth.json）
    if let Err(e) =
        inject_codex_config_write_fault().and_then(|()| write_text_file(&config_path, &cfg_text))
    {
        let rollback_failures = rollback_codex_live_pair(
            &auth_path,
            old_auth.as_deref(),
            &config_path,
            old_config.as_deref(),
        );
        return Err(codex_write_error(e, rollback_failures));
    }

    Ok(())
}

fn rollback_codex_live_with_catalog(
    auth_path: &Path,
    old_auth: Option<&[u8]>,
    config_path: &Path,
    old_config: Option<&[u8]>,
    catalog_path: &Path,
    old_catalog: Option<&[u8]>,
) -> Vec<String> {
    let mut failures = Vec::new();
    if let Err(error) =
        inject_codex_auth_rollback_fault().and_then(|()| restore_codex_file(auth_path, old_auth))
    {
        failures.push(format!("{}: {error}", auth_path.display()));
    }
    for (path, previous) in [(catalog_path, old_catalog), (config_path, old_config)] {
        if let Err(error) = restore_codex_file(path, previous) {
            failures.push(format!("{}: {error}", path.display()));
        }
    }
    failures
}

fn write_codex_live_atomic_with_catalog(
    auth: &Value,
    config_text: &str,
    catalog: Option<&Value>,
) -> Result<(), AppError> {
    let auth_path = get_codex_auth_path();
    let config_path = get_codex_config_path();
    let catalog_path = get_codex_model_catalog_path();
    if let Some(parent) = auth_path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
    }

    let read_previous = |path: &Path| -> Result<Option<Vec<u8>>, AppError> {
        path.exists()
            .then(|| fs::read(path).map_err(|e| AppError::io(path, e)))
            .transpose()
    };
    let old_auth = read_previous(&auth_path)?;
    let old_config = read_previous(&config_path)?;
    let old_catalog = read_previous(&catalog_path)?;

    if !config_text.trim().is_empty() {
        toml::from_str::<toml::Table>(config_text).map_err(|e| AppError::toml(&config_path, e))?;
    }
    // 084：合成写入时兜底补齐 [model_providers.*] 段缺的三键，下次保存/切换即自愈。
    let config_text_owned;
    let config_text = match ensure_model_provider_defaults(config_text) {
        Ok(text) => {
            config_text_owned = text;
            config_text_owned.as_str()
        }
        Err(_) => config_text,
    };

    let rollback = || {
        rollback_codex_live_with_catalog(
            &auth_path,
            old_auth.as_deref(),
            &config_path,
            old_config.as_deref(),
            &catalog_path,
            old_catalog.as_deref(),
        )
    };

    if let Err(error) =
        inject_codex_auth_write_fault().and_then(|()| write_json_file(&auth_path, auth))
    {
        return Err(codex_write_error(error, rollback()));
    }

    let catalog_result = inject_codex_catalog_write_fault().and_then(|()| match catalog {
        Some(value) => write_json_file(&catalog_path, value),
        None if catalog_path.exists() => delete_file(&catalog_path),
        None => Ok(()),
    });
    if let Err(error) = catalog_result {
        return Err(codex_write_error(error, rollback()));
    }

    if let Err(error) =
        inject_codex_config_write_fault().and_then(|()| write_text_file(&config_path, config_text))
    {
        return Err(codex_write_error(error, rollback()));
    }

    Ok(())
}

/// 读取 `~/.codex/config.toml`，若不存在返回空字符串
pub fn read_codex_config_text() -> Result<String, AppError> {
    let path = get_codex_config_path();
    if path.exists() {
        std::fs::read_to_string(&path).map_err(|e| AppError::io(&path, e))
    } else {
        Ok(String::new())
    }
}

/// 对非空的 TOML 文本进行语法校验
pub fn validate_config_toml(text: &str) -> Result<(), AppError> {
    if text.trim().is_empty() {
        return Ok(());
    }
    toml::from_str::<toml::Table>(text)
        .map(|_| ())
        .map_err(|e| AppError::toml(Path::new("config.toml"), e))
}

/// 读取并校验 `~/.codex/config.toml`，返回文本（可能为空）
pub fn read_and_validate_codex_config_text() -> Result<String, AppError> {
    let s = read_codex_config_text()?;
    validate_config_toml(&s)?;
    Ok(s)
}

fn active_codex_model_provider_id(doc: &DocumentMut) -> Option<String> {
    doc.get("model_provider")
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

fn is_custom_codex_model_provider_id(id: &str) -> bool {
    let id = id.trim();
    !id.is_empty()
        && !CODEX_RESERVED_MODEL_PROVIDER_IDS
            .iter()
            .any(|reserved| reserved.eq_ignore_ascii_case(id))
}

/// Extract a bearer token used by a known third-party Codex provider.
///
/// The token may be scoped to the active model provider or, for older files,
/// stored at the top level. The caller still decides whether the active
/// provider is a recognized third-party provider before using this value.
pub fn extract_codex_experimental_bearer_token(config_text: &str) -> Option<String> {
    if !config_text.contains("experimental_bearer_token") {
        return None;
    }
    let doc = config_text.parse::<DocumentMut>().ok()?;
    let provider_id = active_codex_model_provider_id(&doc);
    let top_level = || {
        doc.get("experimental_bearer_token")
            .and_then(|item| item.as_str())
    };
    let token = match provider_id.as_deref() {
        Some(id) if is_custom_codex_model_provider_id(id) => doc
            .get("model_providers")
            .and_then(|item| item.as_table())
            .and_then(|table| table.get(id))
            .and_then(|item| item.as_table())
            .and_then(|table| table.get("experimental_bearer_token"))
            .and_then(|item| item.as_str())
            .or_else(top_level),
        Some(_) | None => top_level(),
    }?;
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_string())
}

fn stable_codex_model_provider_id_from_config(config_text: &str) -> Option<String> {
    let doc = config_text.parse::<DocumentMut>().ok()?;
    let provider_id = active_codex_model_provider_id(&doc)?;

    if is_custom_codex_model_provider_id(&provider_id) {
        Some(provider_id)
    } else {
        None
    }
}

fn codex_model_provider_id_with_table_from_config(
    config_text: &str,
) -> Result<Option<String>, AppError> {
    if config_text.trim().is_empty() {
        return Ok(None);
    }

    let doc = config_text
        .parse::<DocumentMut>()
        .map_err(|e| AppError::Message(format!("Invalid Codex config.toml: {e}")))?;
    let Some(provider_id) = active_codex_model_provider_id(&doc) else {
        return Ok(None);
    };

    let has_provider_table = doc
        .get("model_providers")
        .and_then(|item| item.as_table())
        .and_then(|table| table.get(provider_id.as_str()))
        .is_some();

    Ok(has_provider_table.then_some(provider_id))
}

fn normalize_codex_live_config_model_provider_with_anchors<'a>(
    config_text: &str,
    anchor_config_texts: impl IntoIterator<Item = &'a str>,
) -> Result<String, AppError> {
    if config_text.trim().is_empty() {
        return Ok(config_text.to_string());
    }

    let mut doc = config_text
        .parse::<DocumentMut>()
        .map_err(|e| AppError::Message(format!("Invalid Codex config.toml: {e}")))?;

    let Some(source_provider_id) = active_codex_model_provider_id(&doc) else {
        return Ok(config_text.to_string());
    };

    let has_source_provider_table = doc
        .get("model_providers")
        .and_then(|item| item.as_table())
        .and_then(|table| table.get(source_provider_id.as_str()))
        .is_some();
    if !has_source_provider_table {
        return Ok(config_text.to_string());
    }

    let stable_provider_id = anchor_config_texts
        .into_iter()
        .find_map(stable_codex_model_provider_id_from_config)
        .or_else(|| {
            is_custom_codex_model_provider_id(&source_provider_id)
                .then(|| source_provider_id.clone())
        })
        .unwrap_or_else(|| CC_SWITCH_CODEX_MODEL_PROVIDER_ID.to_string());

    if stable_provider_id == source_provider_id {
        return Ok(config_text.to_string());
    }

    if let Some(model_providers) = doc
        .get_mut("model_providers")
        .and_then(|item| item.as_table_mut())
    {
        let Some(provider_table) = model_providers.remove(source_provider_id.as_str()) else {
            return Ok(config_text.to_string());
        };
        model_providers[stable_provider_id.as_str()] = provider_table;
    }

    rewrite_codex_profile_model_provider_refs(&mut doc, &source_provider_id, &stable_provider_id);
    doc["model_provider"] = toml_edit::value(stable_provider_id.as_str());

    Ok(doc.to_string())
}

fn rewrite_codex_profile_model_provider_refs(
    doc: &mut DocumentMut,
    source_provider_id: &str,
    stable_provider_id: &str,
) {
    let Some(profiles) = doc
        .get_mut("profiles")
        .and_then(|item| item.as_table_like_mut())
    else {
        return;
    };

    let profile_keys: Vec<String> = profiles.iter().map(|(key, _)| key.to_string()).collect();
    for profile_key in profile_keys {
        let Some(profile_table) = profiles
            .get_mut(&profile_key)
            .and_then(|item| item.as_table_like_mut())
        else {
            continue;
        };

        let references_source = profile_table
            .get("model_provider")
            .and_then(|item| item.as_str())
            == Some(source_provider_id);
        if references_source {
            profile_table.insert("model_provider", toml_edit::value(stable_provider_id));
        }
    }
}

/// Keep Codex's active `model_provider` stable across CC Switch provider changes.
///
/// Codex stores and filters resume history by `model_provider`, so switching between
/// provider-specific ids like `rightcode` and `aihubmix` makes history appear to move.
/// We preserve an existing custom provider id when possible and only rewrite the
/// live config text that Codex sees at provider-driven write boundaries.
pub fn normalize_codex_settings_config_model_provider(
    settings: &mut Value,
    anchor_config_text: Option<&str>,
) -> Result<(), AppError> {
    let Some(config_text) = settings
        .get("config")
        .and_then(|value| value.as_str())
        .map(str::to_string)
    else {
        return Ok(());
    };

    let current_config_text = read_codex_config_text().ok();
    let anchors = anchor_config_text
        .into_iter()
        .chain(current_config_text.as_deref());
    let normalized =
        normalize_codex_live_config_model_provider_with_anchors(&config_text, anchors)?;

    if let Some(obj) = settings.as_object_mut() {
        obj.insert("config".to_string(), Value::String(normalized));
    }

    Ok(())
}

fn restore_codex_backfill_model_provider_id(
    config_text: &str,
    template_config_text: &str,
) -> Result<String, AppError> {
    let Some(template_provider_id) =
        codex_model_provider_id_with_table_from_config(template_config_text)?
    else {
        return Ok(config_text.to_string());
    };

    if config_text.trim().is_empty() {
        return Ok(config_text.to_string());
    }

    let mut doc = config_text
        .parse::<DocumentMut>()
        .map_err(|e| AppError::Message(format!("Invalid Codex config.toml: {e}")))?;
    let Some(live_provider_id) = active_codex_model_provider_id(&doc) else {
        return Ok(config_text.to_string());
    };

    if live_provider_id == template_provider_id {
        return Ok(config_text.to_string());
    }

    if let Some(model_providers) = doc
        .get_mut("model_providers")
        .and_then(|item| item.as_table_mut())
    {
        let Some(provider_table) = model_providers.remove(live_provider_id.as_str()) else {
            return Ok(config_text.to_string());
        };
        model_providers[template_provider_id.as_str()] = provider_table;
    } else {
        return Ok(config_text.to_string());
    }

    rewrite_codex_profile_model_provider_refs(&mut doc, &live_provider_id, &template_provider_id);
    doc["model_provider"] = toml_edit::value(template_provider_id.as_str());

    Ok(doc.to_string())
}

/// Convert a Codex live config that was normalized for history stability back
/// to the provider-specific id used by the stored provider template.
pub fn restore_codex_settings_config_model_provider_for_backfill(
    settings: &mut Value,
    template_settings: &Value,
) -> Result<(), AppError> {
    let Some(config_text) = settings
        .get("config")
        .and_then(|value| value.as_str())
        .map(str::to_string)
    else {
        return Ok(());
    };
    let Some(template_config_text) = template_settings
        .get("config")
        .and_then(|value| value.as_str())
    else {
        return Ok(());
    };

    let restored = restore_codex_backfill_model_provider_id(&config_text, template_config_text)?;
    if let Some(obj) = settings.as_object_mut() {
        obj.insert("config".to_string(), Value::String(restored));
    }

    Ok(())
}

/// Atomically write Codex live config after normalizing provider-specific ids.
///
/// Use this for provider-driven live writes. Keep `write_codex_live_atomic` available
/// for exact restore/backup paths that must preserve the config text byte-for-byte.
pub fn write_codex_live_atomic_with_stable_provider(
    auth: &Value,
    config_text_opt: Option<&str>,
) -> Result<(), AppError> {
    match config_text_opt {
        Some(config_text) => {
            let mut settings = serde_json::Map::new();
            settings.insert("config".to_string(), Value::String(config_text.to_string()));
            let mut settings = Value::Object(settings);
            normalize_codex_settings_config_model_provider(&mut settings, None)?;
            let config_text = settings
                .get("config")
                .and_then(|value| value.as_str())
                .unwrap_or(config_text);
            write_codex_live_atomic(auth, Some(config_text))
        }
        None => write_codex_live_atomic(auth, None),
    }
}

pub fn write_codex_provider_live_with_model_catalog(
    settings: &Value,
    auth: &Value,
    config_text: &str,
) -> Result<(), AppError> {
    let live_config_text = read_codex_config_text().ok();
    let mut normalized_settings = settings.clone();
    normalize_codex_settings_config_model_provider(&mut normalized_settings, None)?;
    let normalized_config = normalized_settings
        .get("config")
        .and_then(Value::as_str)
        .unwrap_or(config_text);
    let (projected_config, catalog) = prepare_codex_model_catalog_projection(
        &normalized_settings,
        normalized_config,
        live_config_text.as_deref(),
    )?;

    write_codex_live_atomic_with_catalog(auth, &projected_config, catalog.as_ref())
}

/// Update a field in Codex config.toml using toml_edit (syntax-preserving).
///
/// Supported fields:
/// - `"base_url"`: writes to `[model_providers.<current>].base_url` if `model_provider` exists,
///   otherwise falls back to top-level `base_url`.
/// - `"model"`: writes to top-level `model` field.
///
/// Empty value removes the field.
pub fn update_codex_toml_field(toml_str: &str, field: &str, value: &str) -> Result<String, String> {
    let mut doc = toml_str
        .parse::<DocumentMut>()
        .map_err(|e| format!("TOML parse error: {e}"))?;

    let trimmed = value.trim();

    match field {
        "base_url" => {
            let model_provider = doc
                .get("model_provider")
                .and_then(|item| item.as_str())
                .map(str::to_string);

            if let Some(provider_key) = model_provider {
                // Ensure [model_providers] table exists
                if doc.get("model_providers").is_none() {
                    doc["model_providers"] = toml_edit::table();
                }

                if let Some(model_providers) = doc["model_providers"].as_table_mut() {
                    // Ensure [model_providers.<provider_key>] table exists
                    if !model_providers.contains_key(&provider_key) {
                        model_providers[&provider_key] = toml_edit::table();
                    }

                    if let Some(provider_table) = model_providers[&provider_key].as_table_mut() {
                        if trimmed.is_empty() {
                            provider_table.remove("base_url");
                        } else {
                            provider_table["base_url"] = toml_edit::value(trimmed);
                        }
                        return Ok(doc.to_string());
                    }
                }
            }

            // Fallback: no model_provider or structure mismatch → top-level base_url
            if trimmed.is_empty() {
                doc.as_table_mut().remove("base_url");
            } else {
                doc["base_url"] = toml_edit::value(trimmed);
            }
        }
        "model" => {
            if trimmed.is_empty() {
                doc.as_table_mut().remove("model");
            } else {
                doc["model"] = toml_edit::value(trimmed);
            }
        }
        _ => return Err(format!("unsupported field: {field}")),
    }

    Ok(doc.to_string())
}

/// Remove `base_url` from the active model_provider section only if it matches `predicate`.
/// Also removes top-level `base_url` if it matches.
/// Used by proxy cleanup to strip local proxy URLs without touching user-configured URLs.
pub fn remove_codex_toml_base_url_if(toml_str: &str, predicate: impl Fn(&str) -> bool) -> String {
    let mut doc = match toml_str.parse::<DocumentMut>() {
        Ok(doc) => doc,
        Err(_) => return toml_str.to_string(),
    };

    let model_provider = doc
        .get("model_provider")
        .and_then(|item| item.as_str())
        .map(str::to_string);

    if let Some(provider_key) = model_provider {
        if let Some(model_providers) = doc
            .get_mut("model_providers")
            .and_then(|v| v.as_table_mut())
        {
            if let Some(provider_table) = model_providers
                .get_mut(provider_key.as_str())
                .and_then(|v| v.as_table_mut())
            {
                let should_remove = provider_table
                    .get("base_url")
                    .and_then(|item| item.as_str())
                    .map(&predicate)
                    .unwrap_or(false);
                if should_remove {
                    provider_table.remove("base_url");
                }
            }
        }
    }

    // Fallback: also clean up top-level base_url if it matches
    let should_remove_root = doc
        .get("base_url")
        .and_then(|item| item.as_str())
        .map(&predicate)
        .unwrap_or(false);
    if should_remove_root {
        doc.as_table_mut().remove("base_url");
    }

    doc.to_string()
}

/// Codex `ModelProviderInfo` 的顶层字段:只属于 `[model_providers.<id>]`,
/// 出现在顶层时对 Harness 不生效(`ConfigToml` 拒绝未知字段),属于必须归位的损坏数据。
///
/// 注意(issue 047)：`request_max_retries`/`stream_max_retries`/`stream_idle_timeout_ms`
/// 虽也是 ModelProviderInfo 字段,但社区模板与用户习惯常将其放在顶层作为「全局默认」意图;
/// Codex 对顶层这类键静默忽略(serde 不开启 deny_unknown_fields),所以顶层出现不损坏运行,
/// 与「服务商身份字段」(base_url/凭据/协议)功能损坏级损坏不同——三键不再归位,
/// 保持顶层原样(分层归置于通用层,见 layered_config::routing_paths)。
const CODEX_TOP_LEVEL_ROUTE_FIELDS: &[&str] = &[
    "base_url",
    "experimental_bearer_token",
    "wire_api",
    "requires_openai_auth",
    "name",
    "env_key",
];

/// 把 Codex config.toml 顶层残留的 `ModelProviderInfo` 字段归位到 `[model_providers.<active>]`。
///
/// - active `model_provider` 存在且非保留 id 时,写入该表;
/// - 缺失或指向保留 id 时,创建 `[model_providers.custom]` 并设 `model_provider = "custom"`。
/// - 无顶层路由字段时原样返回(幂等);已有内容、注释与格式尽量保留。
pub fn backfill_codex_top_level_route_fields(config_text: &str) -> String {
    if config_text.trim().is_empty() {
        return config_text.to_string();
    }
    let Ok(mut doc) = config_text.parse::<DocumentMut>() else {
        return config_text.to_string();
    };

    let mut moved_any = false;
    for field in CODEX_TOP_LEVEL_ROUTE_FIELDS {
        if doc.get(field).is_some() {
            moved_any = true;
            break;
        }
    }
    if !moved_any {
        return config_text.to_string();
    }

    // 确定目标 provider id:active 存在且非保留;否则用 custom
    let active = doc
        .get("model_provider")
        .and_then(|item| item.as_str())
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string);
    let target_id = match active.as_deref() {
        Some(id) if is_custom_codex_model_provider_id(id) => id.to_string(),
        _ => "custom".to_string(),
    };

    // 确保 [model_providers.<target_id>] 存在
    if doc.get("model_providers").is_none() {
        doc["model_providers"] = toml_edit::table();
    }
    let has_target = doc["model_providers"]
        .as_table_like()
        .map(|table| table.contains_key(&target_id))
        .unwrap_or(false);
    if !has_target {
        if let Some(table) = doc["model_providers"].as_table_like_mut() {
            table.insert(&target_id, toml_edit::Item::Table(toml_edit::Table::new()));
        }
    }

    // 把顶层路由字段移进目标表
    for field in CODEX_TOP_LEVEL_ROUTE_FIELDS {
        let value = doc.remove(field);
        if let Some(value) = value {
            if let Some(provider_table) = doc["model_providers"][&target_id].as_table_like_mut() {
                provider_table.insert(field, value);
            }
        }
    }

    // active 缺失或保留时,把 model_provider 指向 custom
    let needs_pointer = match active.as_deref() {
        Some(id) => !is_custom_codex_model_provider_id(id),
        None => true,
    };
    if needs_pointer {
        doc["model_provider"] = toml_edit::value("custom");
    }

    doc.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── 084：[model_providers.*] 段补齐写链兑底 ──
    // 实证：当前 73m9 存量配置缺 name/wire_api/requires_openai_auth，Codex 启动报
    // `model_providers.custom: provider name must not be empty`。写链补完后下次保存/切换即自愈。

    #[test]
    fn ensure_provider_defaults_fills_missing_name_wire_api_and_auth() {
        let input = "model_provider = \"custom\"\nmodel = \"gpt-6.1-sol\"\n\n[model_providers.custom]\nbase_url = \"https://connet-z.com/v1\"\n";
        let output = ensure_model_provider_defaults(input).unwrap();
        let parsed: toml::Value = toml::from_str(&output).unwrap();
        let custom = &parsed["model_providers"]["custom"];
        assert_eq!(
            custom["name"].as_str(),
            Some("custom"),
            "缺 name => 自动填段名"
        );
        assert_eq!(custom["wire_api"].as_str(), Some("responses"));
        assert_eq!(custom["requires_openai_auth"].as_bool(), Some(true));
        // 已有字段原样保留
        assert_eq!(custom["base_url"].as_str(), Some("https://connet-z.com/v1"));
        assert_eq!(parsed["model"].as_str(), Some("gpt-6.1-sol"));
    }

    #[test]
    fn ensure_provider_defaults_does_not_touch_existing_fields() {
        let input = concat!(
            "model_provider = \"custom\"\n",
            "\n[model_providers.custom]\n",
            "name = \"Custom V2\"\n",
            "wire_api = \"chat\"\n",
            "requires_openai_auth = false\n",
            "base_url = \"https://x/v1\"\n",
        );
        let output = ensure_model_provider_defaults(input).unwrap();
        // 已有三键不受干扰
        let parsed: toml::Value = toml::from_str(&output).unwrap();
        let custom = &parsed["model_providers"]["custom"];
        assert_eq!(custom["name"].as_str(), Some("Custom V2"));
        assert_eq!(custom["wire_api"].as_str(), Some("chat"));
        assert_eq!(custom["requires_openai_auth"].as_bool(), Some(false));
        // 与原文输入仅可能有规范化差异，不引入额外键
        let inp: toml::Value = toml::from_str(input).unwrap();
        assert_eq!(
            inp["model_providers"]["custom"]["base_url"],
            parsed.clone()["model_providers"]["custom"]["base_url"]
        );
    }

    #[test]
    fn ensure_provider_defaults_leaves_config_without_model_providers_untouched() {
        let input = "model = \"gpt-6-astra\"\napproval_policy = \"never\"\n";
        let output = ensure_model_provider_defaults(input).unwrap();
        assert_eq!(output, input, "没有 [model_providers.*] 时原文返回");
    }

    // ── 既有用例 ──

    #[test]
    fn normalize_live_config_preserves_current_custom_model_provider_id() {
        let current = r#"model_provider = "rightcode"

[model_providers.rightcode]
name = "RightCode"
base_url = "https://rightcode.example/v1"
wire_api = "responses"
"#;
        let target = r#"model_provider = "aihubmix"
model = "gpt-5.4"

[model_providers.aihubmix]
name = "AiHubMix"
base_url = "https://aihubmix.example/v1"
wire_api = "responses"
requires_openai_auth = true

[mcp_servers.context7]
command = "npx"
"#;

        let result =
            normalize_codex_live_config_model_provider_with_anchors(target, Some(current)).unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        assert_eq!(
            parsed.get("model_provider").and_then(|v| v.as_str()),
            Some("rightcode")
        );

        let model_providers = parsed
            .get("model_providers")
            .and_then(|v| v.as_table())
            .expect("model_providers should exist");
        assert!(
            model_providers.get("aihubmix").is_none(),
            "source provider id should not remain in live config"
        );

        let stable_provider = model_providers
            .get("rightcode")
            .expect("stable provider table should exist");
        assert_eq!(
            stable_provider.get("base_url").and_then(|v| v.as_str()),
            Some("https://aihubmix.example/v1")
        );
        assert!(
            parsed.get("mcp_servers").is_some(),
            "unrelated config should be preserved"
        );
    }

    #[test]
    fn normalize_live_config_uses_target_custom_provider_when_current_is_reserved() {
        let current = r#"model_provider = "openai""#;
        let target = r#"model_provider = "aihubmix"

[model_providers.aihubmix]
name = "AiHubMix"
base_url = "https://aihubmix.example/v1"
wire_api = "responses"
"#;

        let result =
            normalize_codex_live_config_model_provider_with_anchors(target, Some(current)).unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        assert_eq!(
            parsed.get("model_provider").and_then(|v| v.as_str()),
            Some("aihubmix")
        );
        assert!(
            parsed
                .get("model_providers")
                .and_then(|v| v.get("aihubmix"))
                .is_some(),
            "target provider id should be kept when there is no reusable live custom id"
        );
    }

    #[test]
    fn normalize_live_config_leaves_official_empty_config_unchanged() {
        let current = r#"model_provider = "rightcode"

[model_providers.rightcode]
base_url = "https://rightcode.example/v1"
"#;

        let result =
            normalize_codex_live_config_model_provider_with_anchors("", Some(current)).unwrap();

        assert_eq!(result, "");
    }

    #[test]
    fn normalize_live_config_rewrites_matching_profile_model_provider_refs() {
        let current = r#"model_provider = "session_anchor"

[model_providers.session_anchor]
name = "Session Anchor"
base_url = "https://anchor.example/v1"
wire_api = "responses"
"#;
        let target = r#"model_provider = "vendor_alpha"
model = "gpt-5.4"
profile = "work"

[model_providers.vendor_alpha]
name = "Vendor Alpha"
base_url = "https://alpha.example/v1"
wire_api = "responses"

[profiles.work]
model_provider = "vendor_alpha"
model = "gpt-5.4"
"#;

        let result =
            normalize_codex_live_config_model_provider_with_anchors(target, Some(current)).unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        assert_eq!(
            parsed.get("model_provider").and_then(|v| v.as_str()),
            Some("session_anchor")
        );
        assert_eq!(
            parsed
                .get("profiles")
                .and_then(|v| v.get("work"))
                .and_then(|v| v.get("model_provider"))
                .and_then(|v| v.as_str()),
            Some("session_anchor"),
            "profile override matching the rewritten provider should stay valid"
        );
    }

    #[test]
    fn normalize_live_config_keeps_unrelated_profile_model_provider_refs() {
        let current = r#"model_provider = "session_anchor"

[model_providers.session_anchor]
name = "Session Anchor"
base_url = "https://anchor.example/v1"
wire_api = "responses"
"#;
        let target = r#"model_provider = "vendor_alpha"
model = "gpt-5.4"

[model_providers.vendor_alpha]
name = "Vendor Alpha"
base_url = "https://alpha.example/v1"
wire_api = "responses"

[model_providers.local_profile]
name = "Local Profile"
base_url = "http://localhost:11434/v1"
wire_api = "responses"

[profiles.local]
model_provider = "local_profile"
model = "local-model"
"#;

        let result =
            normalize_codex_live_config_model_provider_with_anchors(target, Some(current)).unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        assert_eq!(
            parsed
                .get("profiles")
                .and_then(|v| v.get("local"))
                .and_then(|v| v.get("model_provider"))
                .and_then(|v| v.as_str()),
            Some("local_profile"),
            "unrelated profile provider references should be preserved"
        );
        assert!(
            parsed
                .get("model_providers")
                .and_then(|v| v.get("local_profile"))
                .is_some(),
            "unrelated provider tables should also remain available"
        );
    }

    #[test]
    fn normalize_live_config_keeps_stable_provider_across_repeated_switches() {
        let anchor = r#"model_provider = "session_anchor"

[model_providers.session_anchor]
name = "Session Anchor"
base_url = "https://anchor.example/v1"
wire_api = "responses"
"#;
        let first_target = r#"model_provider = "vendor_alpha"

[model_providers.vendor_alpha]
name = "Vendor Alpha"
base_url = "https://alpha.example/v1"
wire_api = "responses"
"#;
        let second_target = r#"model_provider = "vendor_beta"

[model_providers.vendor_beta]
name = "Vendor Beta"
base_url = "https://beta.example/v1"
wire_api = "responses"
"#;

        let first =
            normalize_codex_live_config_model_provider_with_anchors(first_target, Some(anchor))
                .unwrap();
        let second = normalize_codex_live_config_model_provider_with_anchors(
            second_target,
            Some(first.as_str()),
        )
        .unwrap();
        let parsed: toml::Value = toml::from_str(&second).unwrap();

        assert_eq!(
            parsed.get("model_provider").and_then(|v| v.as_str()),
            Some("session_anchor"),
            "stable provider id should not drift across repeated switches"
        );
        assert_eq!(
            parsed
                .get("model_providers")
                .and_then(|v| v.get("session_anchor"))
                .and_then(|v| v.get("base_url"))
                .and_then(|v| v.as_str()),
            Some("https://beta.example/v1")
        );
    }

    #[test]
    fn base_url_writes_into_correct_model_provider_section() {
        let input = r#"model_provider = "any"
model = "gpt-5.1-codex"

[model_providers.any]
name = "any"
wire_api = "responses"
"#;

        let result = update_codex_toml_field(input, "base_url", "https://example.com/v1").unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        let base_url = parsed
            .get("model_providers")
            .and_then(|v| v.get("any"))
            .and_then(|v| v.get("base_url"))
            .and_then(|v| v.as_str())
            .expect("base_url should be in model_providers.any");
        assert_eq!(base_url, "https://example.com/v1");

        // Should NOT have top-level base_url
        assert!(parsed.get("base_url").is_none());

        // wire_api preserved
        let wire_api = parsed
            .get("model_providers")
            .and_then(|v| v.get("any"))
            .and_then(|v| v.get("wire_api"))
            .and_then(|v| v.as_str());
        assert_eq!(wire_api, Some("responses"));
    }

    #[test]
    fn base_url_creates_section_when_missing() {
        let input = r#"model_provider = "custom"
model = "gpt-4"
"#;

        let result = update_codex_toml_field(input, "base_url", "https://custom.api/v1").unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        let base_url = parsed
            .get("model_providers")
            .and_then(|v| v.get("custom"))
            .and_then(|v| v.get("base_url"))
            .and_then(|v| v.as_str())
            .expect("should create section and set base_url");
        assert_eq!(base_url, "https://custom.api/v1");
    }

    #[test]
    fn base_url_falls_back_to_top_level_without_model_provider() {
        let input = r#"model = "gpt-4"
"#;

        let result = update_codex_toml_field(input, "base_url", "https://fallback.api/v1").unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        let base_url = parsed
            .get("base_url")
            .and_then(|v| v.as_str())
            .expect("should set top-level base_url");
        assert_eq!(base_url, "https://fallback.api/v1");
    }

    #[test]
    fn clearing_base_url_removes_only_from_correct_section() {
        let input = r#"model_provider = "any"

[model_providers.any]
name = "any"
base_url = "https://old.api/v1"
wire_api = "responses"

[mcp_servers.context7]
command = "npx"
"#;

        let result = update_codex_toml_field(input, "base_url", "").unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        // base_url removed from model_providers.any
        let any_section = parsed
            .get("model_providers")
            .and_then(|v| v.get("any"))
            .expect("model_providers.any should exist");
        assert!(any_section.get("base_url").is_none());

        // wire_api preserved
        assert_eq!(
            any_section.get("wire_api").and_then(|v| v.as_str()),
            Some("responses")
        );

        // mcp_servers untouched
        assert!(parsed.get("mcp_servers").is_some());
    }

    #[test]
    fn model_field_operates_on_top_level() {
        let input = r#"model_provider = "any"
model = "gpt-4"

[model_providers.any]
name = "any"
"#;

        let result = update_codex_toml_field(input, "model", "gpt-5").unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();
        assert_eq!(parsed.get("model").and_then(|v| v.as_str()), Some("gpt-5"));

        // Clear model
        let result2 = update_codex_toml_field(&result, "model", "").unwrap();
        let parsed2: toml::Value = toml::from_str(&result2).unwrap();
        assert!(parsed2.get("model").is_none());
    }

    #[test]
    fn preserves_comments_and_whitespace() {
        let input = r#"# My Codex config
model_provider = "any"
model = "gpt-4"

# Provider section
[model_providers.any]
name = "any"
base_url = "https://old.api/v1"
"#;

        let result = update_codex_toml_field(input, "base_url", "https://new.api/v1").unwrap();

        // Comments should be preserved
        assert!(result.contains("# My Codex config"));
        assert!(result.contains("# Provider section"));
    }

    #[test]
    fn does_not_misplace_when_profiles_section_follows() {
        let input = r#"model_provider = "any"

[model_providers.any]
name = "any"
base_url = "https://old.api/v1"

[profiles.default]
model = "gpt-4"
"#;

        let result = update_codex_toml_field(input, "base_url", "https://new.api/v1").unwrap();
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        // base_url in correct section
        let base_url = parsed
            .get("model_providers")
            .and_then(|v| v.get("any"))
            .and_then(|v| v.get("base_url"))
            .and_then(|v| v.as_str());
        assert_eq!(base_url, Some("https://new.api/v1"));

        // profiles section untouched
        let profile_model = parsed
            .get("profiles")
            .and_then(|v| v.get("default"))
            .and_then(|v| v.get("model"))
            .and_then(|v| v.as_str());
        assert_eq!(profile_model, Some("gpt-4"));
    }

    #[test]
    fn remove_base_url_if_predicate() {
        let input = r#"model_provider = "any"

[model_providers.any]
name = "any"
base_url = "http://127.0.0.1:5000/v1"
wire_api = "responses"
"#;

        let result =
            remove_codex_toml_base_url_if(input, |url| url.starts_with("http://127.0.0.1"));
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        let any_section = parsed
            .get("model_providers")
            .and_then(|v| v.get("any"))
            .unwrap();
        assert!(any_section.get("base_url").is_none());
        assert_eq!(
            any_section.get("wire_api").and_then(|v| v.as_str()),
            Some("responses")
        );
    }

    #[test]
    fn remove_base_url_if_keeps_non_matching() {
        let input = r#"model_provider = "any"

[model_providers.any]
base_url = "https://production.api/v1"
"#;

        let result =
            remove_codex_toml_base_url_if(input, |url| url.starts_with("http://127.0.0.1"));
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        let base_url = parsed
            .get("model_providers")
            .and_then(|v| v.get("any"))
            .and_then(|v| v.get("base_url"))
            .and_then(|v| v.as_str());
        assert_eq!(base_url, Some("https://production.api/v1"));
    }
    #[test]
    fn backfill_moves_top_level_route_fields_into_active_provider() {
        let input = r#"model_provider = "custom"
model = "gpt-5.6-sol"
base_url = "https://anyrouter.top/v1"
experimental_bearer_token = "sk-secret"
wire_api = "responses"
requires_openai_auth = true
request_max_retries = 6
stream_max_retries = 12
stream_idle_timeout_ms = 600000

[approval]
approval_policy = "never"
"#;

        let result = backfill_codex_top_level_route_fields(input);
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        // 顶层不再残留「路由层专属」字段
        assert!(parsed.get("base_url").is_none());
        assert!(parsed.get("experimental_bearer_token").is_none());
        assert!(parsed.get("wire_api").is_none());
        assert!(parsed.get("requires_openai_auth").is_none());
        // issue 047 后: retry/timeout 三键属通用层,顶层出现不动
        assert_eq!(
            parsed
                .get("request_max_retries")
                .and_then(|v| v.as_integer()),
            Some(6)
        );
        assert_eq!(
            parsed
                .get("stream_max_retries")
                .and_then(|v| v.as_integer()),
            Some(12)
        );
        assert_eq!(
            parsed
                .get("stream_idle_timeout_ms")
                .and_then(|v| v.as_integer()),
            Some(600000)
        );

        // 已移入 [model_providers.custom]
        let provider = parsed
            .get("model_providers")
            .and_then(|v| v.get("custom"))
            .expect("model_providers.custom should exist");
        assert_eq!(
            provider.get("base_url").and_then(|v| v.as_str()),
            Some("https://anyrouter.top/v1")
        );
        assert_eq!(
            provider
                .get("experimental_bearer_token")
                .and_then(|v| v.as_str()),
            Some("sk-secret")
        );
        assert_eq!(
            provider.get("wire_api").and_then(|v| v.as_str()),
            Some("responses")
        );
        assert_eq!(
            provider
                .get("requires_openai_auth")
                .and_then(|v| v.as_bool()),
            Some(true)
        );

        // model / approval 等通用内容保留在顶层
        assert_eq!(
            parsed.get("model").and_then(|v| v.as_str()),
            Some("gpt-5.6-sol")
        );
        assert!(parsed.get("approval").is_some());
    }

    #[test]
    fn backfill_creates_custom_provider_when_model_provider_missing() {
        let input = r#"model = "gpt-5.6-sol"
base_url = "https://anyrouter.top/v1"

[approval]
approval_policy = "never"
"#;

        let result = backfill_codex_top_level_route_fields(input);
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        // 缺失 model_provider 时创建 [model_providers.custom] 并指向它
        assert_eq!(
            parsed.get("model_provider").and_then(|v| v.as_str()),
            Some("custom")
        );
        let provider = parsed
            .get("model_providers")
            .and_then(|v| v.get("custom"))
            .expect("model_providers.custom should exist");
        assert_eq!(
            provider.get("base_url").and_then(|v| v.as_str()),
            Some("https://anyrouter.top/v1")
        );
        assert!(parsed.get("base_url").is_none());
        assert!(parsed.get("approval").is_some());
    }

    #[test]
    fn backfill_creates_custom_when_model_provider_is_reserved() {
        let input = r#"model_provider = "openai"
base_url = "https://anyrouter.top/v1"

[model_providers.openai]
name = "OpenAI"
"#;

        let result = backfill_codex_top_level_route_fields(input);
        let parsed: toml::Value = toml::from_str(&result).unwrap();

        // 保留 id 不能写,归位到新建的 custom
        assert_eq!(
            parsed.get("model_provider").and_then(|v| v.as_str()),
            Some("custom")
        );
        let provider = parsed
            .get("model_providers")
            .and_then(|v| v.get("custom"))
            .expect("model_providers.custom should exist");
        assert_eq!(
            provider.get("base_url").and_then(|v| v.as_str()),
            Some("https://anyrouter.top/v1")
        );
        assert!(parsed.get("base_url").is_none());
        // 原 reserved 表保留
        assert!(parsed
            .get("model_providers")
            .and_then(|v| v.get("openai"))
            .is_some());
    }

    #[test]
    fn backfill_is_idempotent() {
        let input = r#"model_provider = "custom"
model = "gpt-5.6-sol"
base_url = "https://anyrouter.top/v1"

[model_providers.custom]
name = "custom"
wire_api = "responses"
"#;

        let once = backfill_codex_top_level_route_fields(input);
        let twice = backfill_codex_top_level_route_fields(&once);
        assert_eq!(once, twice);
        // base_url 不再出现在顶层区(任何 [section] 表头之前)
        let top_level_part = once.split("[").next().unwrap_or("");
        assert!(!top_level_part.contains("base_url"));
    }

    #[test]
    fn backfill_leaves_clean_config_unchanged() {
        let input = r#"model_provider = "custom"
model = "gpt-5.6-sol"

[model_providers.custom]
name = "custom"
base_url = "https://anyrouter.top/v1"
wire_api = "responses"
"#;

        let result = backfill_codex_top_level_route_fields(input);
        assert_eq!(result, input);
    }
}
