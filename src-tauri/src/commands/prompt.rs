use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Mutex,
};

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::app_config::AppType;
use crate::prompt_files::{GlobalPromptFileSnapshot, GlobalPromptFileWatcher};
use crate::services::PromptService;

const GLOBAL_PROMPT_CHANGED_EVENT: &str = "global-prompt-file-changed";
const GLOBAL_PROMPT_EXIT_REQUESTED_EVENT: &str = "global-prompt-exit-requested";

static NEXT_WATCH_ID: AtomicU64 = AtomicU64::new(1);
static GLOBAL_PROMPT_WATCHERS: Lazy<Mutex<HashMap<u64, GlobalPromptFileWatcher>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[derive(Default)]
pub struct GlobalPromptEditState(AtomicBool);

impl GlobalPromptEditState {
    pub fn is_dirty(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub fn set_dirty(&self, dirty: bool) {
        self.0.store(dirty, Ordering::Release);
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GlobalPromptExitReason {
    Window,
    App,
}

#[derive(Clone, Copy, Serialize)]
struct GlobalPromptExitRequestedPayload {
    reason: GlobalPromptExitReason,
}

pub fn request_global_prompt_exit_confirmation<R: Runtime>(
    app: &AppHandle<R>,
    reason: GlobalPromptExitReason,
) -> bool {
    if !app.state::<GlobalPromptEditState>().is_dirty() {
        return false;
    }

    if let Some(window) = app.get_webview_window("main") {
        #[cfg(target_os = "windows")]
        let _ = window.set_skip_taskbar(false);
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }

    if let Err(error) = app.emit(
        GLOBAL_PROMPT_EXIT_REQUESTED_EVENT,
        GlobalPromptExitRequestedPayload { reason },
    ) {
        log::warn!("Failed to request global prompt exit confirmation: {error}");
    }

    true
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct GlobalPromptChangedPayload {
    app: String,
    path: std::path::PathBuf,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalPromptWatchRegistration {
    watch_id: u64,
    snapshot: GlobalPromptFileSnapshot,
}

impl GlobalPromptWatchRegistration {
    pub fn new(watch_id: u64, snapshot: GlobalPromptFileSnapshot) -> Self {
        Self { watch_id, snapshot }
    }
}

#[tauri::command]
pub async fn read_global_prompt(app: String) -> Result<GlobalPromptFileSnapshot, String> {
    let app_type = AppType::from_str(&app).map_err(|error| error.to_string())?;
    PromptService::read_global_file(app_type).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn save_global_prompt(
    app: String,
    content: String,
) -> Result<GlobalPromptFileSnapshot, String> {
    let app_type = AppType::from_str(&app).map_err(|error| error.to_string())?;
    PromptService::save_global_file(app_type, &content).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_global_prompt_dirty(state: tauri::State<'_, GlobalPromptEditState>, dirty: bool) {
    state.set_dirty(dirty);
}

#[tauri::command]
pub fn confirm_global_prompt_exit(state: tauri::State<'_, GlobalPromptEditState>) {
    state.set_dirty(false);
}

#[tauri::command]
pub async fn watch_global_prompt(
    app: AppHandle,
    app_type: String,
) -> Result<GlobalPromptWatchRegistration, String> {
    let parsed_app = AppType::from_str(&app_type).map_err(|error| error.to_string())?;
    let snapshot = PromptService::read_global_file(parsed_app.clone())?;
    let event_app = parsed_app.as_str().to_string();
    let watcher_app = app.clone();
    let watcher = GlobalPromptFileWatcher::watch(snapshot.path.clone(), move |path| {
        if let Err(error) = watcher_app.emit(
            GLOBAL_PROMPT_CHANGED_EVENT,
            GlobalPromptChangedPayload {
                app: event_app.clone(),
                path,
            },
        ) {
            log::warn!("Failed to emit global prompt change event: {error}");
        }
    })
    .map_err(|error| error.to_string())?;
    let watch_id = NEXT_WATCH_ID.fetch_add(1, Ordering::Relaxed);
    GLOBAL_PROMPT_WATCHERS
        .lock()
        .map_err(|error| error.to_string())?
        .insert(watch_id, watcher);

    Ok(GlobalPromptWatchRegistration { watch_id, snapshot })
}

#[tauri::command]
pub async fn unwatch_global_prompt(watch_id: u64) -> Result<(), String> {
    let watcher = GLOBAL_PROMPT_WATCHERS
        .lock()
        .map_err(|error| error.to_string())?
        .remove(&watch_id);
    drop(watcher);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use tauri::{Listener, Manager};

    use super::{
        confirm_global_prompt_exit, request_global_prompt_exit_confirmation,
        set_global_prompt_dirty, GlobalPromptEditState, GlobalPromptExitReason,
        GLOBAL_PROMPT_EXIT_REQUESTED_EVENT,
    };

    #[test]
    fn global_prompt_dirty_state_round_trips() {
        let state = GlobalPromptEditState::default();
        assert!(!state.is_dirty());

        state.set_dirty(true);
        assert!(state.is_dirty());

        state.set_dirty(false);
        assert!(!state.is_dirty());
    }

    #[test]
    fn dirty_window_exit_emits_a_reason_only_confirmation_request() {
        let app = tauri::test::mock_app();
        app.manage(GlobalPromptEditState::default());
        app.state::<GlobalPromptEditState>().set_dirty(true);

        let (tx, rx) = mpsc::channel();
        app.listen(GLOBAL_PROMPT_EXIT_REQUESTED_EVENT, move |event| {
            tx.send(event.payload().to_owned()).expect("send payload");
        });

        assert!(request_global_prompt_exit_confirmation(
            app.handle(),
            GlobalPromptExitReason::Window,
        ));
        assert_eq!(
            rx.recv().expect("confirmation event"),
            r#"{"reason":"window"}"#
        );
    }

    #[test]
    fn frontend_can_set_the_global_prompt_dirty_state() {
        let app = tauri::test::mock_builder()
            .manage(GlobalPromptEditState::default())
            .invoke_handler(tauri::generate_handler![set_global_prompt_dirty])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("build mock app");
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .expect("build mock webview");

        tauri::test::assert_ipc_response(
            &webview,
            tauri::webview::InvokeRequest {
                cmd: "set_global_prompt_dirty".into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().expect("invoke URL"),
                body: tauri::ipc::InvokeBody::Json(serde_json::json!({ "dirty": true })),
                headers: Default::default(),
                invoke_key: tauri::test::INVOKE_KEY.to_string(),
            },
            Ok(()),
        );

        assert!(app.state::<GlobalPromptEditState>().is_dirty());
    }

    #[test]
    fn frontend_can_confirm_exit_and_clear_the_dirty_state() {
        let app = tauri::test::mock_builder()
            .manage(GlobalPromptEditState::default())
            .invoke_handler(tauri::generate_handler![confirm_global_prompt_exit])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("build mock app");
        app.state::<GlobalPromptEditState>().set_dirty(true);
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .expect("build mock webview");

        tauri::test::assert_ipc_response(
            &webview,
            tauri::webview::InvokeRequest {
                cmd: "confirm_global_prompt_exit".into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().expect("invoke URL"),
                body: tauri::ipc::InvokeBody::default(),
                headers: Default::default(),
                invoke_key: tauri::test::INVOKE_KEY.to_string(),
            },
            Ok(()),
        );

        assert!(!app.state::<GlobalPromptEditState>().is_dirty());
    }
}
