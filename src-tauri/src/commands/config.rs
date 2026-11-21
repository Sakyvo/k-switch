#![allow(non_snake_case)]

use std::collections::HashMap;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};

use once_cell::sync::Lazy;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::app_config::AppType;
use crate::codex_config;
use crate::config::{self, get_claude_settings_path, ConfigStatus};
use crate::settings;
use crate::store::AppState;

#[tauri::command]
pub async fn get_claude_config_status() -> Result<ConfigStatus, String> {
    Ok(config::get_claude_config_status())
}

use std::str::FromStr;

fn invalid_json_format_error(error: serde_json::Error) -> String {
    let lang = settings::get_settings()
        .language
        .unwrap_or_else(|| "zh".to_string());

    match lang.as_str() {
        "en" => format!("Invalid JSON format: {error}"),
        "ja" => format!("JSON形式が無効です: {error}"),
        _ => format!("无效的 JSON 格式: {error}"),
    }
}

fn invalid_toml_format_error(error: toml_edit::TomlError) -> String {
    let lang = settings::get_settings()
        .language
        .unwrap_or_else(|| "zh".to_string());

    match lang.as_str() {
        "en" => format!("Invalid TOML format: {error}"),
        "ja" => format!("TOML形式が無効です: {error}"),
        _ => format!("无效的 TOML 格式: {error}"),
    }
}

fn validate_common_config_snippet(app_type: &str, snippet: &str) -> Result<(), String> {
    if snippet.trim().is_empty() {
        return Ok(());
    }

    match app_type {
        "claude" | "gemini" | "omo" | "omo-slim" => {
            serde_json::from_str::<serde_json::Value>(snippet)
                .map_err(invalid_json_format_error)?;
        }
        "codex" => {
            snippet
                .parse::<toml_edit::DocumentMut>()
                .map_err(invalid_toml_format_error)?;
        }
        _ => {}
    }

    Ok(())
}

#[tauri::command]
pub async fn get_config_status(
    state: State<'_, AppState>,
    app: String,
) -> Result<ConfigStatus, String> {
    match AppType::from_str(&app).map_err(|e| e.to_string())? {
        AppType::Claude => Ok(config::get_claude_config_status()),
        AppType::ClaudeDesktop => {
            let status = crate::claude_desktop_config::get_status(
                state.db.as_ref(),
                state.proxy_service.is_running().await,
            )
            .map_err(|e| e.to_string())?;
            Ok(ConfigStatus {
                exists: status.configured,
                path: status.config_library_path.unwrap_or_default(),
            })
        }
        AppType::Codex => {
            let auth_path = codex_config::get_codex_auth_path();
            let exists = auth_path.exists();
            let path = codex_config::get_codex_config_dir()
                .to_string_lossy()
                .to_string();

            Ok(ConfigStatus { exists, path })
        }
        AppType::Gemini => {
            let env_path = crate::gemini_config::get_gemini_env_path();
            let exists = env_path.exists();
            let path = crate::gemini_config::get_gemini_dir()
                .to_string_lossy()
                .to_string();

            Ok(ConfigStatus { exists, path })
        }
        AppType::OpenCode => {
            let config_path = crate::opencode_config::get_opencode_config_path();
            let exists = config_path.exists();
            let path = crate::opencode_config::get_opencode_dir()
                .to_string_lossy()
                .to_string();

            Ok(ConfigStatus { exists, path })
        }
        AppType::OpenClaw => {
            let config_path = crate::openclaw_config::get_openclaw_config_path();
            let exists = config_path.exists();
            let path = crate::openclaw_config::get_openclaw_dir()
                .to_string_lossy()
                .to_string();

            Ok(ConfigStatus { exists, path })
        }
        AppType::Hermes => {
            let config_path = crate::hermes_config::get_hermes_config_path();
            let exists = config_path.exists();
            let path = crate::hermes_config::get_hermes_dir()
                .to_string_lossy()
                .to_string();

            Ok(ConfigStatus { exists, path })
        }
    }
}

#[tauri::command]
pub async fn get_claude_code_config_path() -> Result<String, String> {
    Ok(get_claude_settings_path().to_string_lossy().to_string())
}

#[tauri::command]
pub async fn get_config_dir(app: String) -> Result<String, String> {
    let dir = match AppType::from_str(&app).map_err(|e| e.to_string())? {
        AppType::Claude => config::get_claude_config_dir(),
        AppType::ClaudeDesktop => {
            crate::claude_desktop_config::get_config_library_path().map_err(|e| e.to_string())?
        }
        AppType::Codex => codex_config::get_codex_config_dir(),
        AppType::Gemini => crate::gemini_config::get_gemini_dir(),
        AppType::OpenCode => crate::opencode_config::get_opencode_dir(),
        AppType::OpenClaw => crate::openclaw_config::get_openclaw_dir(),
        AppType::Hermes => crate::hermes_config::get_hermes_dir(),
    };

    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn open_config_folder(handle: AppHandle, app: String) -> Result<bool, String> {
    let config_dir = match AppType::from_str(&app).map_err(|e| e.to_string())? {
        AppType::Claude => config::get_claude_config_dir(),
        AppType::ClaudeDesktop => {
            crate::claude_desktop_config::get_config_library_path().map_err(|e| e.to_string())?
        }
        AppType::Codex => codex_config::get_codex_config_dir(),
        AppType::Gemini => crate::gemini_config::get_gemini_dir(),
        AppType::OpenCode => crate::opencode_config::get_opencode_dir(),
        AppType::OpenClaw => crate::openclaw_config::get_openclaw_dir(),
        AppType::Hermes => crate::hermes_config::get_hermes_dir(),
    };

    if !config_dir.exists() {
        std::fs::create_dir_all(&config_dir).map_err(|e| format!("创建目录失败: {e}"))?;
    }

    handle
        .opener()
        .open_path(config_dir.to_string_lossy().to_string(), None::<String>)
        .map_err(|e| format!("打开文件夹失败: {e}"))?;

    Ok(true)
}

/// 选择一个终端可执行文件，返回其路径。用于 Windows 自定义终端设置。
#[tauri::command]
pub async fn pick_executable_file(
    app: AppHandle,
    #[allow(non_snake_case)] defaultPath: Option<String>,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::FilePath;

    let initial = defaultPath
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty());

    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut builder = app.dialog().file();
        if let Some(path) = initial {
            builder = builder.set_directory(path);
        }
        #[cfg(target_os = "windows")]
        {
            builder = builder.add_filter("可执行文件", &["exe", "bat", "cmd"]);
        }
        builder.blocking_pick_file()
    })
    .await
    .map_err(|e| format!("弹出文件选择器失败: {e}"))?;

    match result {
        Some(FilePath::Path(path)) => Ok(Some(path.to_string_lossy().to_string())),
        Some(_) => Ok(None),
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn pick_directory(
    app: AppHandle,
    #[allow(non_snake_case)] defaultPath: Option<String>,
) -> Result<Option<String>, String> {
    let initial = defaultPath
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty());

    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut builder = app.dialog().file();
        if let Some(path) = initial {
            builder = builder.set_directory(path);
        }
        builder.blocking_pick_folder()
    })
    .await
    .map_err(|e| format!("弹出目录选择器失败: {e}"))?;

    match result {
        Some(file_path) => {
            let resolved = file_path
                .simplified()
                .into_path()
                .map_err(|e| format!("解析选择的目录失败: {e}"))?;
            Ok(Some(resolved.to_string_lossy().to_string()))
        }
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn get_app_config_path() -> Result<String, String> {
    let config_path = config::get_app_config_path();
    Ok(config_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn open_app_config_folder(handle: AppHandle) -> Result<bool, String> {
    let config_dir = config::get_app_config_dir();

    if !config_dir.exists() {
        std::fs::create_dir_all(&config_dir).map_err(|e| format!("创建目录失败: {e}"))?;
    }

    handle
        .opener()
        .open_path(config_dir.to_string_lossy().to_string(), None::<String>)
        .map_err(|e| format!("打开文件夹失败: {e}"))?;

    Ok(true)
}

/// 打开任意一条配置目录路径（配置目录行中“当前显示”的路径）。
///
/// - 缺失目录会先创建再打开。
/// - 只读取传入路径，不持久化任何设置，也不改写覆盖值。
/// - 打开失败时返回错误，调用方只需提示错误，不改动路径状态。
///
/// 这个命令与 `open_config_folder(app)` 的区别：后者解析应用实际配置目录，
/// 而本命令打开行里显示的字符串——包括用户还没保存的草稿路径。草稿不会被
/// 落盘。
/// 106：检查本地路径是否存在（用于配置目录页只显示存在的 harness）
#[tauri::command]
pub async fn directory_exists(path: String) -> Result<bool, String> {
    if path.trim().is_empty() {
        return Ok(false);
    }
    Ok(tokio::fs::metadata(&path)
        .await
        .map(|m| m.is_dir())
        .unwrap_or(false))
}

#[tauri::command]
pub async fn open_directory_path(handle: AppHandle, path: String) -> Result<bool, String> {
    let dir = ensure_dir_for_open(&path)?;

    handle
        .opener()
        .open_path(dir.to_string_lossy().to_string(), None::<String>)
        .map_err(|e| format!("打开文件夹失败: {e}"))?;

    Ok(true)
}

/// 为“打开文件夹”准备目录：空路径报错，缺失目录先创建。
/// 返回规范化后的路径，供 opener 使用。
fn ensure_dir_for_open(path: &str) -> Result<std::path::PathBuf, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("配置目录路径为空".to_string());
    }
    let dir = std::path::PathBuf::from(trimmed);

    if !dir.exists() {
        std::fs::create_dir_all(&dir).map_err(|e| format!("创建目录失败: {e}"))?;
    }
    Ok(dir)
}

#[tauri::command]
pub async fn get_claude_common_config_snippet(
    state: tauri::State<'_, crate::store::AppState>,
) -> Result<Option<String>, String> {
    state
        .db
        .get_config_snippet("claude")
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_claude_common_config_snippet(
    snippet: String,
    state: tauri::State<'_, crate::store::AppState>,
) -> Result<(), String> {
    let is_cleared = snippet.trim().is_empty();

    if !snippet.trim().is_empty() {
        serde_json::from_str::<serde_json::Value>(&snippet).map_err(invalid_json_format_error)?;
    }

    let value = if is_cleared { None } else { Some(snippet) };

    state
        .db
        .set_config_snippet("claude", value)
        .map_err(|e| e.to_string())?;
    state
        .db
        .set_config_snippet_cleared("claude", is_cleared)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn get_common_config_snippet(
    app_type: String,
    state: tauri::State<'_, crate::store::AppState>,
) -> Result<Option<String>, String> {
    state
        .db
        .get_config_snippet(&app_type)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_common_config_snippet(
    app_type: String,
    snippet: String,
    state: tauri::State<'_, crate::store::AppState>,
) -> Result<(), String> {
    let is_cleared = snippet.trim().is_empty();
    let old_snippet = state
        .db
        .get_config_snippet(&app_type)
        .map_err(|e| e.to_string())?;

    validate_common_config_snippet(&app_type, &snippet)?;

    let value = if is_cleared { None } else { Some(snippet) };

    if matches!(app_type.as_str(), "claude" | "codex" | "gemini") {
        if let Some(legacy_snippet) = old_snippet
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            let app = AppType::from_str(&app_type).map_err(|e| e.to_string())?;
            crate::services::provider::ProviderService::migrate_legacy_common_config_usage(
                state.inner(),
                app,
                legacy_snippet,
            )
            .map_err(|e| e.to_string())?;
        }
    }

    state
        .db
        .set_config_snippet(&app_type, value)
        .map_err(|e| e.to_string())?;
    state
        .db
        .set_config_snippet_cleared(&app_type, is_cleared)
        .map_err(|e| e.to_string())?;

    if matches!(app_type.as_str(), "claude" | "codex" | "gemini") {
        let app = AppType::from_str(&app_type).map_err(|e| e.to_string())?;
        crate::services::provider::ProviderService::sync_current_provider_for_app(
            state.inner(),
            app,
        )
        .map_err(|e| e.to_string())?;
    }

    if app_type == "omo"
        && state
            .db
            .get_current_omo_provider("opencode", "omo")
            .map_err(|e| e.to_string())?
            .is_some()
    {
        crate::services::OmoService::write_config_to_file(
            state.inner(),
            &crate::services::omo::STANDARD,
        )
        .map_err(|e| e.to_string())?;
    }
    if app_type == "omo-slim"
        && state
            .db
            .get_current_omo_provider("opencode", "omo-slim")
            .map_err(|e| e.to_string())?
            .is_some()
    {
        crate::services::OmoService::write_config_to_file(
            state.inner(),
            &crate::services::omo::SLIM,
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ========== 分层配置命令 ==========

/// 合成有效配置并返回每个条目的来源层。
///
/// `common` 省略表示使用 `default`：由后端直接读取磁盘实时视图。
#[tauri::command]
pub async fn compose_provider_layered_config(
    app: String,
    routing: serde_json::Value,
    common: Option<serde_json::Value>,
) -> Result<crate::layered_config::LayeredConfig, String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    let common = match common {
        Some(value) => value,
        None => {
            crate::layered_config::read_live_common_config(&app_type).map_err(|e| e.to_string())?
        }
    };
    Ok(crate::layered_config::compose_layered_config(
        &routing, &common, None,
    ))
}

/// 渲染该应用将写入 Harness 的全部有效配置文件（规范化原生文本，凭据已脱敏并调色）
///
/// Codex 的凭据不进入预览：auth.json 仅由 CodexAuthSection 供编辑。
#[tauri::command]
pub async fn effective_files(
    app: String,
    routing: serde_json::Value,
    common: Option<serde_json::Value>,
) -> Result<Vec<crate::layered_config::EffectiveFile>, String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    let common = match common {
        Some(value) => value,
        None => {
            crate::layered_config::read_live_common_config(&app_type).map_err(|e| e.to_string())?
        }
    };
    Ok(crate::layered_config::effective_files(
        &app_type, &routing, &common, None,
    ))
}

/// 读取 `default` 通用配置（磁盘实时视图，已剥离路由字段）
#[tauri::command]
pub async fn read_default_common_config(app: String) -> Result<serde_json::Value, String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    crate::layered_config::read_live_common_config(&app_type).map_err(|e| e.to_string())
}

/// 保存 `default` 通用配置：只原子改写磁盘上的通用部分
#[tauri::command]
pub async fn save_default_common_config(
    app: String,
    common: serde_json::Value,
) -> Result<(), String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    crate::layered_config::save_live_common_config(&app_type, &common).map_err(|e| e.to_string())
}

/// 把一份完整配置文本拆成路由与通用两段
#[tauri::command]
pub async fn split_provider_config_text(
    app: String,
    text: String,
) -> Result<crate::layered_config::SplitConfigText, String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    crate::layered_config::split_config_text(&app_type, &text).map_err(|e| e.to_string())
}

/// 把两段文本合回一份完整配置文本
#[tauri::command]
pub async fn merge_provider_config_text(
    app: String,
    #[allow(non_snake_case)] routingText: String,
    #[allow(non_snake_case)] commonText: String,
) -> Result<String, String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    crate::layered_config::merge_config_text(&app_type, &routingText, &commonText)
        .map_err(|e| e.to_string())
}

// ---------- 实时监听 ----------

static NEXT_LIVE_WATCH_ID: AtomicU64 = AtomicU64::new(1);
static LIVE_CONFIG_WATCHERS: Lazy<Mutex<HashMap<u64, crate::layered_config::LiveConfigWatcher>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

const LIVE_CONFIG_CHANGED_EVENT: &str = "live-config-changed";

/// 开始监听某 Harness 的实际配置；外部改动时发射 `live-config-changed` 事件
#[tauri::command]
pub async fn watch_live_config(handle: AppHandle, app: String) -> Result<u64, String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    let event_app = app_type.as_str().to_string();
    let watcher_handle = handle.clone();
    let watcher = crate::layered_config::LiveConfigWatcher::watch(app_type.clone(), move || {
        if let Err(error) = watcher_handle.emit(LIVE_CONFIG_CHANGED_EVENT, event_app.clone()) {
            log::warn!("Failed to emit live config change event: {error}");
        }
    })
    .map_err(|e| e.to_string())?;
    let watch_id = NEXT_LIVE_WATCH_ID.fetch_add(1, Ordering::Relaxed);
    LIVE_CONFIG_WATCHERS
        .lock()
        .map_err(|e| e.to_string())?
        .insert(watch_id, watcher);
    Ok(watch_id)
}

/// 停止监听
#[tauri::command]
pub async fn unwatch_live_config(watch_id: u64) -> Result<(), String> {
    let watcher = LIVE_CONFIG_WATCHERS
        .lock()
        .map_err(|e| e.to_string())?
        .remove(&watch_id);
    drop(watcher);
    Ok(())
}

/// 列出全部通用配置档案；`default` 的内容取自磁盘实时视图
#[tauri::command]
pub fn list_common_config_profiles_live(
    state: State<'_, AppState>,
    app: String,
    kind: Option<String>,
) -> Result<Vec<crate::provider::CommonConfigProfile>, String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    crate::common_config_templates::list_profiles_with_live_default_by_kind(
        &state.db,
        &app_type,
        kind.as_deref(),
    )
    .map_err(|e| e.to_string())
}

/// 明确把一个档案应用到磁盘
#[tauri::command]
pub fn apply_common_config_profile(
    state: State<'_, AppState>,
    app: String,
    #[allow(non_snake_case)] profileId: String,
) -> Result<(), String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    crate::common_config_templates::apply_profile_to_disk_transactional(
        &state.db, &app_type, &profileId,
    )
    .map_err(|e| e.to_string())
}

/// 分级校验一段通用配置：返回必须拒绝的错误与可忽略的警告。
/// 警告只给路径，不含任何配置值。
#[tauri::command]
pub fn classify_common_config_content(
    app: String,
    content: String,
) -> Result<crate::common_config_validation::ValidationOutcome, String> {
    let app_type = AppType::from_str(&app).map_err(|e| e.to_string())?;
    crate::common_config_validation::classify_common_config(&app_type, &content)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::ensure_dir_for_open;

    #[test]
    fn ensure_dir_for_open_rejects_empty_path() {
        let err = ensure_dir_for_open("   ").unwrap_err();
        assert!(err.contains("路径为空"), "unexpected: {err}");
    }

    #[test]
    fn ensure_dir_for_open_creates_missing_directory() {
        let base = std::env::temp_dir().join(format!("cc_switch_open_dir_{}", std::process::id()));
        let target = base.join("nested").join("deep");
        let path_str = target.to_string_lossy().to_string();

        let resolved = ensure_dir_for_open(&path_str).expect("should create");
        assert!(resolved.exists(), "directory should exist after ensure");
        assert!(resolved.is_dir(), "should be a directory");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn ensure_dir_for_open_preserves_existing_directory() {
        let base =
            std::env::temp_dir().join(format!("cc_switch_open_existing_{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();

        let resolved = ensure_dir_for_open(&base.to_string_lossy()).expect("should pass");
        assert!(resolved.exists());
        assert!(resolved.is_dir());

        let _ = std::fs::remove_dir_all(&base);
    }
}

#[tauri::command]
pub async fn extract_common_config_snippet(
    appType: String,
    settingsConfig: Option<String>,
    state: tauri::State<'_, crate::store::AppState>,
) -> Result<String, String> {
    let app = AppType::from_str(&appType).map_err(|e| e.to_string())?;

    if let Some(settings_config) = settingsConfig.filter(|s| !s.trim().is_empty()) {
        let settings: serde_json::Value =
            serde_json::from_str(&settings_config).map_err(invalid_json_format_error)?;

        return crate::services::provider::ProviderService::extract_common_config_snippet_from_settings(
            app,
            &settings,
        )
        .map_err(|e| e.to_string());
    }

    crate::services::provider::ProviderService::extract_common_config_snippet(&state, app)
        .map_err(|e| e.to_string())
}
