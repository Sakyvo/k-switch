//! pi 供应商母配置命令（ADR 0008：磁盘真相直读直写 + 文件监听）。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use once_cell::sync::Lazy;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::error::AppError;
use crate::pi_models::{self, PiModelsDocument, PiModelsFileState};
use crate::prompt_files::GlobalPromptFileWatcher;

const PI_MODELS_CHANGED_EVENT: &str = "pi-models-changed";

static PI_MODELS_WATCHERS: Lazy<Mutex<HashMap<u64, GlobalPromptFileWatcher>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
static NEXT_PI_WATCH_ID: Lazy<AtomicU64> = Lazy::new(|| AtomicU64::new(1));

/// 母配置文件路径（尊重测试/覆盖目录注入）
#[allow(dead_code)] // 056/057 接线后移除
fn pi_models_path() -> PathBuf {
    crate::config::get_home_dir()
        .join(".pi")
        .join("agent")
        .join("models.json")
}

#[allow(dead_code)] // 057 重命名警告接线后移除
fn pi_settings_path() -> PathBuf {
    let mut base = pi_models_path();
    base.pop(); // models.json -> agent/
    base.join("settings.json")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PiProviderEntry {
    pub key: String,
    pub config: serde_json::Value,
    pub builtin_inheritance: bool,
    pub models_count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PiBrokenInfo {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PiModelsSnapshot {
    pub path: String,
    pub state: String, // "missing" | "loaded" | "broken"
    pub providers: Vec<PiProviderEntry>,
    pub broken: Option<PiBrokenInfo>,
}

fn snapshot_from_state(path: &Path, state: PiModelsFileState) -> PiModelsSnapshot {
    match state {
        PiModelsFileState::Missing => PiModelsSnapshot {
            path: path.display().to_string(),
            state: "missing".into(),
            providers: Vec::new(),
            broken: None,
        },
        PiModelsFileState::Loaded(doc) => {
            let providers = doc
                .provider_keys()
                .into_iter()
                .map(|key| {
                    let config = doc.providers().get(&key).cloned().unwrap_or_default();
                    let builtin = PiModelsDocument::is_builtin_inheritance(&key, &config);
                    let models_count = config
                        .get("models")
                        .and_then(|m| m.as_array())
                        .map(|a| a.len())
                        .unwrap_or(0);
                    PiProviderEntry {
                        key,
                        config,
                        builtin_inheritance: builtin,
                        models_count,
                    }
                })
                .collect();
            PiModelsSnapshot {
                path: path.display().to_string(),
                state: "loaded".into(),
                providers,
                broken: None,
            }
        }
        PiModelsFileState::Broken {
            message,
            line,
            column,
        } => PiModelsSnapshot {
            path: path.display().to_string(),
            state: "broken".into(),
            providers: Vec::new(),
            broken: Some(PiBrokenInfo {
                message,
                line,
                column,
            }),
        },
    }
}

fn current_snapshot() -> Result<PiModelsSnapshot, String> {
    let path = pi_models_path();
    Ok(snapshot_from_state(&path, pi_models::load_pi_models(&path)))
}

#[tauri::command]
pub async fn pi_get_models_snapshot() -> Result<PiModelsSnapshot, String> {
    current_snapshot()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PiRawText {
    pub path: String,
    pub content: String,
    pub exists: bool,
}

#[tauri::command]
pub async fn pi_get_raw_text() -> Result<PiRawText, String> {
    let path = pi_models_path();
    if !path.exists() {
        return Ok(PiRawText {
            path: path.display().to_string(),
            content: String::new(),
            exists: false,
        });
    }
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    Ok(PiRawText {
        path: path.display().to_string(),
        content,
        exists: true,
    })
}

/// 修复模式保存：内容必须能解析为 JSON 对象才落盘
#[tauri::command]
pub async fn pi_save_raw_text(content: String) -> Result<PiModelsSnapshot, String> {
    let path = pi_models_path();
    let parsed: serde_json::Value =
        serde_json::from_str(&content).map_err(|e| format!("JSON 无效: {e}"))?;
    if !parsed.is_object() {
        return Err("顶层必须是 JSON 对象".into());
    }
    let doc = PiModelsDocument::from_root(parsed.as_object().unwrap().clone());
    pi_models::save_pi_models(&path, &doc).map_err(|e| e.to_string())?;
    current_snapshot()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PiWatchRegistration {
    pub watch_id: u64,
    pub snapshot: PiModelsSnapshot,
}

#[tauri::command]
pub async fn pi_watch_models(app: AppHandle) -> Result<PiWatchRegistration, String> {
    let snapshot = current_snapshot()?;
    let watcher_path = pi_models_path();
    let emitter = app.clone();
    let watcher = GlobalPromptFileWatcher::watch(watcher_path, move |_path| {
        if let Err(error) = emitter.emit(PI_MODELS_CHANGED_EVENT, ()) {
            log::warn!("Failed to emit pi models change event: {error}");
        }
    })
    .map_err(|error| error.to_string())?;
    let watch_id = NEXT_PI_WATCH_ID.fetch_add(1, Ordering::Relaxed);
    PI_MODELS_WATCHERS
        .lock()
        .map_err(|error| error.to_string())?
        .insert(watch_id, watcher);

    Ok(PiWatchRegistration { watch_id, snapshot })
}

#[tauri::command]
pub async fn pi_reorder_providers(order: Vec<String>) -> Result<PiModelsSnapshot, String> {
    let mut doc = load_document().map_err(|e| e.to_string())?;
    doc.reorder_providers(&order).map_err(|e| e.to_string())?;
    save_document(&doc).map_err(|e| e.to_string())?;
    current_snapshot()
}

/// 供应商整体保存（新增或编辑；新增时追加末尾）。
/// `is_default_provider` 由调用方通过只读检测传入（重命名警告在 rename 命令中）。
#[tauri::command]
pub async fn pi_save_provider(
    key: String,
    original_key: Option<String>,
    config: serde_json::Value,
) -> Result<PiModelsSnapshot, String> {
    let mut doc = load_document().map_err(|e| e.to_string())?;
    match original_key {
        Some(orig) if orig != key => {
            // 重命名：改键保序；defaultProvider 命中时返回警告标记（由前端呈现）
            let is_default = pi_models::read_pi_default_provider(&settings_path())
                .map_err(|e| e.to_string())?
                .as_deref()
                == Some(orig.as_str());
            doc.rename_provider(&orig, &key, is_default)
                .map_err(|e| e.to_string())?;
            doc.update_provider(&key, config)
                .map_err(|e| e.to_string())?;
        }
        Some(orig) => {
            doc.update_provider(&orig, config)
                .map_err(|e| e.to_string())?;
        }
        None => {
            doc.add_provider(&key, config).map_err(|e| e.to_string())?;
        }
    }
    save_document(&doc).map_err(|e| e.to_string())?;
    current_snapshot()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PiRenameCheck {
    pub is_default_provider: bool,
}

/// 重命名预检：只读检测 settings.json 的 defaultProvider（不写该文件）
#[tauri::command]
pub async fn pi_check_rename(key: String) -> Result<PiRenameCheck, String> {
    let is_default = pi_models::read_pi_default_provider(&settings_path())
        .map_err(|e| e.to_string())?
        .as_deref()
        == Some(key.as_str());
    Ok(PiRenameCheck {
        is_default_provider: is_default,
    })
}

#[tauri::command]
pub async fn pi_delete_provider(key: String) -> Result<PiModelsSnapshot, String> {
    let mut doc = load_document().map_err(|e| e.to_string())?;
    doc.delete_provider(&key).map_err(|e| e.to_string())?;
    save_document(&doc).map_err(|e| e.to_string())?;
    current_snapshot()
}

// --- 模型操作（058）---

#[tauri::command]
pub async fn pi_save_model(
    provider_key: String,
    original_model_id: Option<String>,
    model: serde_json::Value,
) -> Result<PiModelsSnapshot, String> {
    let mut doc = load_document().map_err(|e| e.to_string())?;
    match original_model_id {
        Some(orig) => {
            doc.update_model(&provider_key, &orig, model)
                .map_err(|e| e.to_string())?;
        }
        None => {
            doc.add_model(&provider_key, model)
                .map_err(|e| e.to_string())?;
        }
    }
    save_document(&doc).map_err(|e| e.to_string())?;
    current_snapshot()
}

#[tauri::command]
pub async fn pi_delete_model(
    provider_key: String,
    model_id: String,
) -> Result<PiModelsSnapshot, String> {
    let mut doc = load_document().map_err(|e| e.to_string())?;
    doc.delete_model(&provider_key, &model_id)
        .map_err(|e| e.to_string())?;
    save_document(&doc).map_err(|e| e.to_string())?;
    current_snapshot()
}

#[tauri::command]
pub async fn pi_reorder_models(
    provider_key: String,
    order: Vec<String>,
) -> Result<PiModelsSnapshot, String> {
    let mut doc = load_document().map_err(|e| e.to_string())?;
    doc.reorder_models(&provider_key, &order)
        .map_err(|e| e.to_string())?;
    save_document(&doc).map_err(|e| e.to_string())?;
    current_snapshot()
}

// ──────────────────────────────────────────────────────────────
// 073: pi 模型测试——与主卡模型测试共享同一个流式内核。
// 经由 Claude 适配器提取 base_url / apiKey / headers;api 类型到
// api_format 的映射由 pi_api_format_for_test 完成。
// ──────────────────────────────────────────────────────────────

/// api 类型 → 流式内核请求格式
pub(crate) fn pi_api_format_for_test(api_type: &str) -> Option<&'static str> {
    match api_type {
        "openai-completions" => Some("openai_chat"),
        "openai-responses" | "azure-openai-responses" => Some("openai_responses"),
        "anthropic-messages" => Some("anthropic"),
        "google-generative-ai" => Some("gemini_native"),
        _ => None,
    }
}

/// 为测试构造瞬时 Provider。生命周期仅在本次请求。Claude 链路用 env 规则。
pub(crate) fn build_pi_check_provider(
    base_url: &str,
    api_key: &str,
    headers: Option<&serde_json::Value>,
    model_id: &str,
) -> Result<crate::provider::Provider, String> {
    use crate::provider::{Provider, ProviderMeta, ProviderTestConfig};

    let mut settings_config = serde_json::json!({
        "env": {
            "ANTHROPIC_BASE_URL": base_url,
            "ANTHROPIC_AUTH_TOKEN": api_key,
        },
    });
    if let Some(h) = headers {
        if h.is_object() {
            settings_config["headers"] = h.clone();
        }
    }

    let mut provider =
        Provider::with_id("pi-check".into(), "pi-check".into(), settings_config, None);
    provider.meta = Some(ProviderMeta {
        test_config: Some(ProviderTestConfig {
            enabled: true,
            test_model: Some(model_id.to_string()),
            ..Default::default()
        }),
        ..Default::default()
    });
    Ok(provider)
}

/// pi 供应商内模型测试(pi 供应商内模型测试)。以表单当前内容构造瞬时供应商,
/// 走 Claude 分发路径,与主卡测试共用语义。
#[tauri::command]
pub async fn pi_check_model(
    state: tauri::State<'_, crate::store::AppState>,
    base_url: String,
    api_key: String,
    api_type: String,
    headers: Option<serde_json::Value>,
    model_id: String,
) -> Result<crate::services::stream_check::StreamCheckResult, String> {
    let api_format = pi_api_format_for_test(&api_type)
        .ok_or_else(|| format!("该 API 类型({api_type})暂不支持流式测试"))?
        .to_string();

    let provider = build_pi_check_provider(&base_url, &api_key, headers.as_ref(), &model_id)
        .map_err(|e| e.to_string())?;

    // 命令形态凭据按字面值参与测试:附非阻断提示标记
    let literal_credential_note = api_key.starts_with('!');

    let config = state
        .db
        .get_stream_check_config()
        .map_err(|e| e.to_string())?;
    let mut result = crate::services::stream_check::StreamCheckService::check_with_retry(
        &crate::app_config::AppType::Claude,
        &provider,
        &config,
        None,
        None,
        Some(api_format),
    )
    .await
    .map_err(|e| e.to_string())?;

    if literal_credential_note {
        result.message = format!("{}({})", result.message, t_literal_note());
    }
    Ok(result)
}

fn t_literal_note() -> String {
    "该凭据为命令形态，已按字面值测试".to_string()
}

/// 按协议拉取模型列表：openai 系走 Bearer /models；anthropic 系走 x-api-key；
/// 其余协议明确不支持（引导手动输入）
#[tauri::command]
pub async fn pi_fetch_models(
    base_url: String,
    api_key: String,
    api_type: String,
    headers: Option<serde_json::Value>,
) -> Result<Vec<crate::services::model_fetch::FetchedModel>, String> {
    let extra = header_map_from_json(headers.as_ref());
    match api_type.as_str() {
        "openai-completions" | "openai-responses" | "azure-openai-responses" => {
            crate::services::model_fetch::fetch_models_with_headers(
                &base_url,
                &api_key,
                false,
                None,
                extra.as_ref(),
            )
            .await
        }
        "anthropic-messages" => {
            crate::services::model_fetch::fetch_models_anthropic_with_headers(
                &base_url,
                &api_key,
                extra.as_ref(),
            )
            .await
        }
        other => Err(format!(
            "该 API 类型（{other}）暂不支持拉取模型，请手动输入"
        )),
    }
}

/// 把前端草稿里的请求头转成 `HeaderMap`。
///
/// 非法头名或含换行的非法值直接忽略（不执行、不猜解），交给真实请求的默认行为；
/// 不在此处清洗任何既有磁盘配置。
fn header_map_from_json(value: Option<&serde_json::Value>) -> Option<HeaderMap> {
    let object = value?.as_object()?;
    let mut map = HeaderMap::new();
    for (key, raw) in object {
        let Some(text) = raw.as_str() else { continue };
        let (Ok(name), Ok(header_value)) = (
            HeaderName::try_from(key.as_str()),
            HeaderValue::try_from(text),
        ) else {
            continue;
        };
        map.insert(name, header_value);
    }
    (!map.is_empty()).then_some(map)
}

/// Pi 模型初值（前端添加模型时注入）
#[tauri::command]
pub async fn pi_new_model_defaults(model_id: String) -> Result<serde_json::Value, String> {
    Ok(pi_models::pi_new_model_defaults(&model_id))
}

/// 画像判定：命中目录返回画像初值，未命中返回 None（前端「重置默认」用）
#[tauri::command]
pub async fn pi_model_profile_defaults(
    model_id: String,
) -> Result<Option<serde_json::Value>, String> {
    Ok(pi_models::pi_model_profile_defaults(&model_id))
}

#[tauri::command]
pub async fn pi_unwatch_models(watch_id: u64) -> Result<(), String> {
    let watcher = PI_MODELS_WATCHERS
        .lock()
        .map_err(|error| error.to_string())?
        .remove(&watch_id);
    drop(watcher);
    Ok(())
}

// ---- pi 全局提示词文件(ADR 0004 磁盘真相) ----

const PI_PROMPT_CHANGED_EVENT: &str = "pi-prompt-changed";

static PI_PROMPT_WATCHERS: Lazy<Mutex<HashMap<u64, GlobalPromptFileWatcher>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
static NEXT_PI_PROMPT_WATCH_ID: Lazy<AtomicU64> = Lazy::new(|| AtomicU64::new(1));

fn pi_prompt_path(name: &str) -> Result<PathBuf, String> {
    crate::pi_prompts::pi_prompt_file_path(name).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn pi_read_prompt(
    name: String,
) -> Result<crate::prompt_files::GlobalPromptFileSnapshot, String> {
    crate::pi_prompts::read_pi_prompt_file(&name).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn pi_save_prompt(
    name: String,
    content: String,
) -> Result<crate::prompt_files::GlobalPromptFileSnapshot, String> {
    crate::pi_prompts::save_pi_prompt_file(&name, &content).map_err(|error| error.to_string())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PiPromptChangedPayload {
    name: String,
    path: PathBuf,
}

#[tauri::command]
pub async fn pi_watch_prompt(
    app: AppHandle,
    name: String,
) -> Result<crate::commands::prompt::GlobalPromptWatchRegistration, String> {
    let path = pi_prompt_path(&name)?;
    let snapshot =
        crate::pi_prompts::read_pi_prompt_file(&name).map_err(|error| error.to_string())?;
    let event_name = name.clone();
    let watcher_app = app.clone();
    let watcher = GlobalPromptFileWatcher::watch(path, move |path| {
        if let Err(error) = watcher_app.emit(
            PI_PROMPT_CHANGED_EVENT,
            PiPromptChangedPayload {
                name: event_name.clone(),
                path,
            },
        ) {
            log::warn!("Failed to emit pi prompt change event: {error}");
        }
    })
    .map_err(|error| error.to_string())?;
    let watch_id = NEXT_PI_PROMPT_WATCH_ID.fetch_add(1, Ordering::Relaxed);
    PI_PROMPT_WATCHERS
        .lock()
        .map_err(|error| error.to_string())?
        .insert(watch_id, watcher);

    Ok(crate::commands::prompt::GlobalPromptWatchRegistration::new(
        watch_id, snapshot,
    ))
}

#[tauri::command]
pub async fn pi_unwatch_prompt(watch_id: u64) -> Result<(), String> {
    let watcher = PI_PROMPT_WATCHERS
        .lock()
        .map_err(|error| error.to_string())?
        .remove(&watch_id);
    drop(watcher);
    Ok(())
}

/// 供后续切片使用的内部工具：当前文档（loaded 才有）
#[allow(dead_code)] // 056/057 接线后移除
pub(crate) fn load_document() -> Result<PiModelsDocument, AppError> {
    let path = pi_models_path();
    match pi_models::load_pi_models(&path) {
        PiModelsFileState::Loaded(doc) => Ok(doc),
        PiModelsFileState::Missing => Ok(PiModelsDocument::default()),
        PiModelsFileState::Broken { message, .. } => Err(AppError::InvalidInput(format!(
            "母配置文件损坏，请先在修复模式中处理: {message}"
        ))),
    }
}

#[allow(dead_code)] // 056/057 接线后移除
pub(crate) fn save_document(doc: &PiModelsDocument) -> Result<(), AppError> {
    pi_models::save_pi_models(&pi_models_path(), doc)
}

#[allow(dead_code)] // 057 重命名警告接线后移除
pub(crate) fn settings_path() -> PathBuf {
    pi_settings_path()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    fn temp_home() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    #[serial]
    fn get_pi_config_dir_returns_agent_dir_under_home() {
        // temp_home 夹具注入 HOME/CC_SWITCH_HOME 由 support 侧处理；这里仅验证路径形状
        let dir = get_pi_config_dir().expect("pi config dir");
        assert!(dir.contains(".pi"), "unexpected dir: {dir}");
        assert!(dir.contains("agent"), "unexpected dir: {dir}");
    }

    #[tokio::test]
    #[serial]
    async fn reorder_save_delete_flow_round_trips_disk() {
        let tmp = temp_home();
        std::env::set_var("CC_SWITCH_TEST_HOME", tmp.path());

        // 首次保存创建骨架
        let snapshot = pi_save_provider(
            "胖猫".into(),
            None,
            serde_json::json!({"baseUrl": "https://a.example", "api": "openai-completions", "apiKey": "sk-1"}),
        )
        .await
        .unwrap();
        assert_eq!(snapshot.providers.len(), 1);
        assert_eq!(snapshot.providers[0].key, "胖猫");

        // 追加第二个
        pi_save_provider(
            "WONG".into(),
            None,
            serde_json::json!({"baseUrl": "https://b.example", "api": "anthropic-messages"}),
        )
        .await
        .unwrap();

        // 重排
        let snapshot = pi_reorder_providers(vec!["WONG".into(), "胖猫".into()])
            .await
            .unwrap();
        assert_eq!(
            snapshot
                .providers
                .iter()
                .map(|p| p.key.as_str())
                .collect::<Vec<_>>(),
            vec!["WONG", "胖猫"]
        );

        // 编辑（原键保存）
        let snapshot = pi_save_provider(
            "WONG".into(),
            Some("WONG".into()),
            serde_json::json!({"baseUrl": "https://b2.example", "api": "anthropic-messages", "extra": {"keep": 1}}),
        )
        .await
        .unwrap();
        let wong = &snapshot.providers[0];
        assert_eq!(wong.config["baseUrl"], "https://b2.example");
        assert_eq!(wong.config["extra"]["keep"], 1);

        // 重命名预检（settings.json 不存在 → false）
        let check = pi_check_rename("WONG".into()).await.unwrap();
        assert!(!check.is_default_provider);

        // 删除
        let snapshot = pi_delete_provider("胖猫".into()).await.unwrap();
        assert_eq!(snapshot.providers.len(), 1);

        std::env::remove_var("CC_SWITCH_TEST_HOME");
    }

    #[tokio::test]
    #[serial]
    async fn rename_warns_when_target_is_default_provider() {
        let tmp = temp_home();
        let settings = tmp.path().join(".pi").join("agent").join("settings.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        std::fs::write(&settings, r#"{"defaultProvider": "胖猫"}"#).unwrap();
        std::env::set_var("CC_SWITCH_TEST_HOME", tmp.path());

        pi_save_provider(
            "胖猫".into(),
            None,
            serde_json::json!({"baseUrl": "https://a"}),
        )
        .await
        .unwrap();

        let check = pi_check_rename("胖猫".into()).await.unwrap();
        assert!(check.is_default_provider);

        // settings.json 保持只读（字节不变）
        let before = std::fs::read(&settings).unwrap();
        pi_save_provider(
            "老猫".into(),
            Some("胖猫".into()),
            serde_json::json!({"baseUrl": "https://a"}),
        )
        .await
        .unwrap();
        assert_eq!(std::fs::read(&settings).unwrap(), before);

        std::env::remove_var("CC_SWITCH_TEST_HOME");
    }

    #[tokio::test]
    #[serial]
    async fn model_ops_flow() {
        let tmp = temp_home();
        std::env::set_var("CC_SWITCH_TEST_HOME", tmp.path());

        pi_save_provider(
            "p".into(),
            None,
            serde_json::json!({"baseUrl": "https://a", "models": []}),
        )
        .await
        .unwrap();

        // 初值注入
        let defaults = pi_new_model_defaults("m1".into()).await.unwrap();
        assert_eq!(defaults["contextWindow"], 1_048_576);
        assert_eq!(defaults["input"], serde_json::json!(["text", "image"]));

        pi_save_model("p".into(), None, defaults).await.unwrap();
        let snapshot = pi_get_models_snapshot().await.unwrap();
        assert_eq!(snapshot.providers[0].models_count, 1);

        // 重复 id 拒绝
        assert!(pi_save_model(
            "p".into(),
            None,
            pi_new_model_defaults("m1".into()).await.unwrap()
        )
        .await
        .is_err());

        // 编辑
        let mut model = pi_new_model_defaults("m1".into()).await.unwrap();
        model["name"] = serde_json::json!("M1 改");
        pi_save_model("p".into(), Some("m1".into()), model)
            .await
            .unwrap();

        // 删除
        pi_delete_model("p".into(), "m1".into()).await.unwrap();
        let snapshot = pi_get_models_snapshot().await.unwrap();
        assert_eq!(snapshot.providers[0].models_count, 0);

        std::env::remove_var("CC_SWITCH_TEST_HOME");
    }

    #[tokio::test]
    async fn pi_model_profile_defaults_returns_some_only_for_catalog_hits() {
        let hit = pi_model_profile_defaults("zai/glm-5.3".into())
            .await
            .unwrap();
        let hit = hit.expect("glm-5.3 命中画像");
        assert_eq!(hit["input"], serde_json::json!(["text"]));
        assert!(pi_model_profile_defaults("m1".into())
            .await
            .unwrap()
            .is_none());
    }

    #[test]
    fn pi_check_model_maps_api_types_to_stream_formats() {
        assert_eq!(
            pi_api_format_for_test("openai-completions"),
            Some("openai_chat")
        );
        assert_eq!(
            pi_api_format_for_test("openai-responses"),
            Some("openai_responses")
        );
        assert_eq!(
            pi_api_format_for_test("azure-openai-responses"),
            Some("openai_responses")
        );
        assert_eq!(
            pi_api_format_for_test("anthropic-messages"),
            Some("anthropic")
        );
        assert_eq!(
            pi_api_format_for_test("google-generative-ai"),
            Some("gemini_native")
        );
        assert!(pi_api_format_for_test("custom-weird").is_none());
    }

    #[test]
    fn pi_check_model_builds_provider_with_standard_env_shape() {
        let provider = build_pi_check_provider("https://a.example/v1", "sk-abc", None, "glm-5.2")
            .expect("瞬时 Provider 构造成");

        let env = provider.settings_config["env"].as_object().unwrap();
        assert_eq!(env["ANTHROPIC_BASE_URL"], "https://a.example/v1");
        assert_eq!(env["ANTHROPIC_AUTH_TOKEN"], "sk-abc");

        let meta = provider.meta.as_ref().unwrap();
        assert!(meta.usage_script.is_none());
        let tc = meta.test_config.as_ref().unwrap();
        assert_eq!(tc.test_model.as_deref(), Some("glm-5.2"));
    }
}

/// 102：pi 配置目录（models.json 所在目录，ADR-0008/0011 语义）。
/// 只读展示用：设置页高级区与关于页本地路径区。
#[tauri::command]
pub fn get_pi_config_dir() -> Result<String, String> {
    let path = pi_models_path();
    // models.json -> agent/
    let mut dir = path;
    dir.pop();
    Ok(dir.to_string_lossy().to_string())
}

/// 107：返回 pi 模型画像目录原文（生效目录：本机缓存 → 内置种子，见 ADR 0015）
#[tauri::command]
pub fn get_pi_model_profiles_snapshot() -> crate::pi_profile_catalog::CatalogSnapshot {
    crate::pi_profile_catalog::CatalogSnapshot::from(&crate::pi_profile_catalog::current())
}

/// 手动检查更新：忽略 24h 窗口
#[tauri::command]
pub async fn refresh_pi_model_profiles() -> crate::pi_profile_catalog::CatalogSnapshot {
    crate::pi_profile_catalog::refresh(true).await
}

/// 恢复内置版本：删缓存、切回种子、关闭自动更新
#[tauri::command]
pub fn restore_builtin_pi_model_profiles(
) -> Result<crate::pi_profile_catalog::CatalogSnapshot, String> {
    let snapshot = crate::pi_profile_catalog::restore_builtin();
    let mut settings = crate::settings::get_settings();
    settings.pi_profiles_auto_update = false;
    crate::settings::update_settings(settings).map_err(|e| e.to_string())?;
    Ok(snapshot)
}

// ---------------------------------------------------------------------------
// 178：自定义请求头模板库（K Switch 私有数据，不属于 pi 母配置）
// ---------------------------------------------------------------------------

/// 模板库快照：`broken` 非空时前端必须禁止保存，避免把损坏文件当空库覆盖。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PiHeaderTemplatesSnapshot {
    pub templates: Vec<crate::pi_header_templates::PiHeaderTemplate>,
    pub broken: Option<String>,
}

fn load_templates_snapshot() -> Result<PiHeaderTemplatesSnapshot, String> {
    use crate::pi_header_templates::{load_templates, TemplatesState};
    match load_templates(&crate::pi_header_templates::templates_path())
        .map_err(|e| e.to_string())?
    {
        TemplatesState::Missing => Ok(PiHeaderTemplatesSnapshot {
            templates: Vec::new(),
            broken: None,
        }),
        TemplatesState::Loaded(templates) => Ok(PiHeaderTemplatesSnapshot {
            templates,
            broken: None,
        }),
        TemplatesState::Broken(reason) => Ok(PiHeaderTemplatesSnapshot {
            templates: Vec::new(),
            broken: Some(reason),
        }),
    }
}

/// 列出模板库（只读，不改磁盘）
#[tauri::command]
pub fn pi_header_templates_list() -> Result<PiHeaderTemplatesSnapshot, String> {
    load_templates_snapshot()
}

/// 新建/重命名/编辑一个模板：整库原子写，校验失败返回错误码
#[tauri::command]
pub fn pi_header_templates_upsert(
    name: String,
    original_name: Option<String>,
    headers: std::collections::BTreeMap<String, String>,
) -> Result<PiHeaderTemplatesSnapshot, String> {
    use crate::pi_header_templates::{
        load_templates, save_templates, upsert_template, PiHeaderTemplate, TemplatesState,
    };
    let path = crate::pi_header_templates::templates_path();
    let existing = match load_templates(&path).map_err(|e| e.to_string())? {
        TemplatesState::Missing => Vec::new(),
        TemplatesState::Loaded(templates) => templates,
        TemplatesState::Broken(reason) => return Err(reason),
    };
    let template = PiHeaderTemplate {
        name: name.trim().to_string(),
        headers,
    };
    let next = upsert_template(&existing, original_name.as_deref(), template)
        .map_err(|issue| issue.code())?;
    save_templates(&path, &next).map_err(|e| e.to_string())?;
    Ok(PiHeaderTemplatesSnapshot {
        templates: next,
        broken: None,
    })
}

/// 删除一个自定义模板（内置模板不在库中，无法经此删除）
#[tauri::command]
pub fn pi_header_templates_delete(name: String) -> Result<PiHeaderTemplatesSnapshot, String> {
    use crate::pi_header_templates::{
        load_templates, remove_template, save_templates, TemplatesState,
    };
    let path = crate::pi_header_templates::templates_path();
    let existing = match load_templates(&path).map_err(|e| e.to_string())? {
        TemplatesState::Missing => Vec::new(),
        TemplatesState::Loaded(templates) => templates,
        TemplatesState::Broken(reason) => return Err(reason),
    };
    let next = remove_template(&existing, &name);
    save_templates(&path, &next).map_err(|e| e.to_string())?;
    Ok(PiHeaderTemplatesSnapshot {
        templates: next,
        broken: None,
    })
}

/// 解析整段粘贴文本；错误只返回行号/头名，不回显值
#[tauri::command]
pub fn pi_header_templates_parse_paste(text: String) -> Result<Vec<(String, String)>, String> {
    crate::pi_header_templates::parse_pasted_headers(&text).map_err(|issue| issue.code())
}

/// 校验一组头（应用/另存前复用同一套静态非认证语义）
#[tauri::command]
pub fn pi_header_templates_validate(
    name: String,
    headers: std::collections::BTreeMap<String, String>,
    existing_names: Option<Vec<String>>,
) -> Result<(), String> {
    use crate::pi_header_templates::{validate_template, PiHeaderTemplate};
    let template = PiHeaderTemplate { name, headers };
    validate_template(&template, &existing_names.unwrap_or_default()).map_err(|issue| issue.code())
}
