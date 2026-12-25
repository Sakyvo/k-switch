#![allow(non_snake_case)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;

use crate::session_manager;
use crate::session_manager::cache::{Decision, SessionScanCache};

/// 后台扫描完成后通知前端静默替换列表。
pub const SESSIONS_UPDATED_EVENT: &str = "sessions-updated";

/// 启动后延迟预热，避开首屏渲染。
pub const PREWARM_DELAY: Duration = Duration::from_secs(3);

#[tauri::command]
pub async fn list_sessions(
    app: AppHandle,
    cache: State<'_, Arc<SessionScanCache>>,
    force: Option<bool>,
) -> Result<Vec<session_manager::SessionMeta>, String> {
    let cache = cache.inner().clone();
    let force = force.unwrap_or(false);

    tauri::async_runtime::spawn_blocking(move || resolve_sessions(&app, &cache, force))
        .await
        .map_err(|e| format!("Failed to scan sessions: {e}"))
}

/// 解析一次列表请求：命中缓存即刻返回，过期时先给旧值再安排后台刷新。
fn resolve_sessions(
    app: &AppHandle,
    cache: &Arc<SessionScanCache>,
    force: bool,
) -> Vec<session_manager::SessionMeta> {
    let (sessions, needs_refresh) =
        resolve_cached(cache, force, Instant::now(), session_manager::scan_sessions);

    if needs_refresh {
        spawn_background_refresh(app.clone(), cache.clone());
    }

    sessions
}

/// 纯决策部分：返回列表与是否需要在后台刷新。
fn resolve_cached<S>(
    cache: &SessionScanCache,
    force: bool,
    now: Instant,
    scan: S,
) -> (Vec<session_manager::SessionMeta>, bool)
where
    S: FnOnce() -> Vec<session_manager::SessionMeta>,
{
    match cache.decide(force, now) {
        Decision::Cached => (cache.snapshot().unwrap_or_default(), false),
        Decision::Stale => (cache.snapshot().unwrap_or_default(), true),
        Decision::Empty => {
            let sessions = scan();
            cache.store(sessions.clone(), now);
            (sessions, false)
        }
    }
}

/// 在后台线程重扫并通知前端。已有刷新在跑时直接返回。
fn spawn_background_refresh(app: AppHandle, cache: Arc<SessionScanCache>) {
    if !cache.begin_background_refresh() {
        return;
    }

    std::thread::spawn(move || refresh_and_notify(app, cache));
}

/// 启动预热：延迟 `PREWARM_DELAY` 后扫一次，冷盘成本不落在用户点击上。
pub fn spawn_prewarm(app: AppHandle, cache: Arc<SessionScanCache>) {
    std::thread::spawn(move || {
        std::thread::sleep(PREWARM_DELAY);
        if !cache.begin_background_refresh() {
            return;
        }
        refresh_and_notify(app, cache);
    });
}

fn refresh_and_notify(app: AppHandle, cache: Arc<SessionScanCache>) {
    // 扫描 panic 不能让缓存永久停在“刷新中”。
    let scanned = std::panic::catch_unwind(session_manager::scan_sessions).ok();
    let updated = scanned.is_some();
    cache.finish_background_refresh(scanned, Instant::now());
    if updated {
        let _ = app.emit(SESSIONS_UPDATED_EVENT, ());
    }
}

#[tauri::command]
pub async fn get_session_messages(
    providerId: String,
    sourcePath: String,
) -> Result<Vec<session_manager::SessionMessage>, String> {
    let provider_id = providerId.clone();
    let source_path = sourcePath.clone();
    tauri::async_runtime::spawn_blocking(move || {
        session_manager::load_messages(&provider_id, &source_path)
    })
    .await
    .map_err(|e| format!("Failed to load session messages: {e}"))?
}

#[tauri::command]
pub async fn launch_session_terminal(
    command: String,
    cwd: Option<String>,
    custom_config: Option<String>,
) -> Result<bool, String> {
    let command = command.clone();
    let cwd = cwd.clone();
    let custom_config = custom_config.clone();

    // Read preferred terminal from global settings
    let preferred = crate::settings::get_preferred_terminal();
    // Map global setting terminal names to session terminal names
    // Global uses "iterm2", session terminal uses "iterm"
    let target = match preferred.as_deref() {
        Some("iterm2") => "iterm".to_string(),
        Some(t) => t.to_string(),
        None => "terminal".to_string(), // Default to Terminal.app on macOS
    };

    tauri::async_runtime::spawn_blocking(move || {
        session_manager::terminal::launch_terminal(
            &target,
            &command,
            cwd.as_deref(),
            custom_config.as_deref(),
        )
    })
    .await
    .map_err(|e| format!("Failed to launch terminal: {e}"))??;

    Ok(true)
}

#[tauri::command]
pub async fn delete_session(
    cache: State<'_, Arc<SessionScanCache>>,
    providerId: String,
    sessionId: String,
    sourcePath: String,
) -> Result<bool, String> {
    let provider_id = providerId.clone();
    let session_id = sessionId.clone();
    let source_path = sourcePath.clone();

    let deleted = tauri::async_runtime::spawn_blocking(move || {
        session_manager::delete_session(&provider_id, &session_id, &source_path)
    })
    .await
    .map_err(|e| format!("Failed to delete session: {e}"))??;

    if deleted {
        cache.forget(&providerId, &sessionId);
    }

    Ok(deleted)
}

#[tauri::command]
pub async fn delete_sessions(
    cache: State<'_, Arc<SessionScanCache>>,
    items: Vec<session_manager::DeleteSessionRequest>,
) -> Result<Vec<session_manager::DeleteSessionOutcome>, String> {
    let outcomes =
        tauri::async_runtime::spawn_blocking(move || session_manager::delete_sessions(&items))
            .await
            .map_err(|e| format!("Failed to delete sessions: {e}"))?;

    for outcome in outcomes.iter().filter(|outcome| outcome.success) {
        cache.forget(&outcome.provider_id, &outcome.session_id);
    }

    Ok(outcomes)
}

/// 打开会话记录的项目目录。
///
/// 会话浏览是只读查看：目录不存在时报错而不是创建它。
#[tauri::command]
pub async fn open_session_project_dir(app: AppHandle, path: String) -> Result<bool, String> {
    let dir = validate_session_project_dir(&path)?;

    app.opener()
        .open_path(dir.to_string_lossy().to_string(), None::<String>)
        .map_err(|e| format!("打开文件夹失败: {e}"))?;

    Ok(true)
}

/// 校验要打开的项目目录：空路径、相对路径与不存在的目录都拒绝。
fn validate_session_project_dir(path: &str) -> Result<std::path::PathBuf, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("项目目录为空".to_string());
    }

    let dir = std::path::PathBuf::from(trimmed);
    if !dir.is_absolute() {
        return Err(format!("项目目录不是绝对路径: {trimmed}"));
    }
    if !dir.is_dir() {
        return Err(format!("项目目录不存在: {trimmed}"));
    }

    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn existing_directory_is_accepted() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().to_string_lossy().to_string();
        assert!(validate_session_project_dir(&path).is_ok());
    }

    #[test]
    fn missing_directory_is_never_created() {
        let temp = tempdir().expect("tempdir");
        let missing = temp.path().join("gone");
        let path = missing.to_string_lossy().to_string();

        assert!(validate_session_project_dir(&path).is_err());
        assert!(!missing.exists(), "must not create the directory");
    }

    #[test]
    fn empty_path_is_rejected() {
        assert!(validate_session_project_dir("   ").is_err());
    }

    #[test]
    fn relative_path_is_rejected() {
        assert!(validate_session_project_dir("some/relative/dir").is_err());
    }

    mod scan_cache_contract {
        use super::super::resolve_cached;
        use crate::session_manager::cache::SessionScanCache;
        use crate::session_manager::SessionMeta;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::time::{Duration, Instant};

        fn meta(session_id: &str) -> SessionMeta {
            SessionMeta {
                provider_id: "pi".to_string(),
                session_id: session_id.to_string(),
                title: None,
                summary: None,
                project_dir: None,
                created_at: None,
                last_active_at: None,
                source_path: None,
                resume_command: None,
            }
        }

        fn counting_scan(
            calls: &AtomicUsize,
            payload: Vec<SessionMeta>,
        ) -> impl FnOnce() -> Vec<SessionMeta> + '_ {
            move || {
                calls.fetch_add(1, Ordering::SeqCst);
                payload
            }
        }

        #[test]
        fn empty_cache_scans_before_answering() {
            let cache = SessionScanCache::default();
            let calls = AtomicUsize::new(0);

            let (sessions, refresh) = resolve_cached(
                &cache,
                false,
                Instant::now(),
                counting_scan(&calls, vec![meta("a")]),
            );

            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert!(!refresh);
            assert_eq!(sessions.len(), 1);
        }

        #[test]
        fn fresh_cache_answers_without_scanning() {
            let now = Instant::now();
            let cache = SessionScanCache::default();
            cache.store(vec![meta("a")], now);
            let calls = AtomicUsize::new(0);

            let (sessions, refresh) = resolve_cached(
                &cache,
                false,
                now + Duration::from_secs(10),
                counting_scan(&calls, vec![meta("b")]),
            );

            assert_eq!(calls.load(Ordering::SeqCst), 0);
            assert!(!refresh);
            assert_eq!(sessions[0].session_id, "a");
        }

        #[test]
        fn stale_cache_answers_with_old_value_and_asks_for_refresh() {
            let now = Instant::now();
            let cache = SessionScanCache::default();
            cache.store(vec![meta("a")], now);
            let calls = AtomicUsize::new(0);

            let (sessions, refresh) = resolve_cached(
                &cache,
                false,
                now + Duration::from_secs(61),
                counting_scan(&calls, vec![meta("b")]),
            );

            assert_eq!(calls.load(Ordering::SeqCst), 0);
            assert!(refresh);
            assert_eq!(sessions[0].session_id, "a");
        }

        #[test]
        fn force_ignores_a_fresh_cache() {
            let now = Instant::now();
            let cache = SessionScanCache::default();
            cache.store(vec![meta("a")], now);
            let calls = AtomicUsize::new(0);

            let (sessions, refresh) =
                resolve_cached(&cache, true, now, counting_scan(&calls, vec![meta("b")]));

            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert!(!refresh);
            assert_eq!(sessions[0].session_id, "b");
        }
    }
}
