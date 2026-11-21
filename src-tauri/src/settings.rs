use serde::{Deserialize, Serialize};
use std::fs;
#[cfg(unix)]
use std::io::Write;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

use crate::app_config::AppType;
use crate::error::AppError;
use crate::services::skill::SyncMethod;

/// 自定义端点配置（历史兼容，实际存储在 provider.meta.custom_endpoints）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEndpoint {
    pub url: String,
    pub added_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_used: Option<i64>,
}

fn default_true() -> bool {
    true
}

/// 主页面显示的应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisibleApps {
    #[serde(default = "default_true")]
    pub claude: bool,
    #[serde(
        rename = "claude-desktop",
        alias = "claudeDesktop",
        alias = "claude_desktop",
        default = "default_true"
    )]
    pub claude_desktop: bool,
    #[serde(default = "default_true")]
    pub codex: bool,
    #[serde(default = "default_true")]
    pub gemini: bool,
    #[serde(default = "default_true")]
    pub opencode: bool,
    #[serde(default = "default_true")]
    pub openclaw: bool,
    #[serde(default)]
    pub hermes: bool,
    #[serde(default = "default_true")]
    pub pi: bool,
}

impl Default for VisibleApps {
    fn default() -> Self {
        Self {
            claude: true,
            claude_desktop: true,
            codex: true,
            gemini: true,
            opencode: true,
            openclaw: true,
            hermes: false, // 默认不显示，需用户手动启用
            pi: true,
        }
    }
}

impl VisibleApps {
    /// Check if the specified app is visible
    pub fn is_visible(&self, app: &AppType) -> bool {
        match app {
            AppType::Claude => self.claude,
            AppType::ClaudeDesktop => self.claude_desktop,
            AppType::Codex => self.codex,
            AppType::Gemini => self.gemini,
            AppType::OpenCode => self.opencode,
            AppType::OpenClaw => self.openclaw,
            AppType::Hermes => self.hermes,
        }
    }
}

/// WebDAV 同步状态（持久化同步进度信息）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WebDavSyncStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_sync_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_remote_etag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_local_manifest_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_remote_manifest_hash: Option<String>,
}

fn default_remote_root() -> String {
    crate::identity::DEFAULT_WEBDAV_ROOT.to_string()
}
fn default_profile() -> String {
    "default".to_string()
}

/// WebDAV 同步设置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavSyncSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub auto_sync: bool,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default = "default_remote_root")]
    pub remote_root: String,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub status: WebDavSyncStatus,
}

impl Default for WebDavSyncSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_sync: false,
            base_url: String::new(),
            username: String::new(),
            password: String::new(),
            remote_root: default_remote_root(),
            profile: default_profile(),
            status: WebDavSyncStatus::default(),
        }
    }
}

impl WebDavSyncSettings {
    pub fn validate(&self) -> Result<(), crate::error::AppError> {
        if self.base_url.trim().is_empty() {
            return Err(crate::error::AppError::localized(
                "webdav.base_url.required",
                "WebDAV 地址不能为空",
                "WebDAV URL is required.",
            ));
        }
        if self.username.trim().is_empty() {
            return Err(crate::error::AppError::localized(
                "webdav.username.required",
                "WebDAV 用户名不能为空",
                "WebDAV username is required.",
            ));
        }
        Ok(())
    }

    pub fn normalize(&mut self) {
        self.base_url = self.base_url.trim().to_string();
        self.username = self.username.trim().to_string();
        self.remote_root = self.remote_root.trim().to_string();
        self.profile = self.profile.trim().to_string();
        if self.remote_root.is_empty() {
            self.remote_root = default_remote_root();
        }
        if self.profile.is_empty() {
            self.profile = default_profile();
        }
    }

    /// Returns true if all credential fields are blank (no config to persist).
    fn is_empty(&self) -> bool {
        self.base_url.is_empty() && self.username.is_empty() && self.password.is_empty()
    }
}

/// 应用设置结构
///
/// 自定义终端的启动协议：决定如何把一个批处理/脚本交给自定义可执行文件。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum TerminalProtocol {
    /// 命令提示符：`exe /K <bat>`
    #[default]
    Cmd,
    /// PowerShell：`exe -NoExit -Command "& '<bat>'"`
    Powershell,
    /// Windows Terminal：`exe cmd /K <bat>`
    WindowsTerminal,
}

impl TerminalProtocol {
    /// 从可执行文件名推荐一个启动协议（仅按文件名启发式推断，可被用户覆盖）。
    /// - 含 `powershell`/`pwsh` → PowerShell
    /// - 含 `wt`/`windowsterminal` → Windows Terminal
    /// - 其余（含 `cmd`）→ Cmd
    pub fn recommend_from_exe_name(exe: &str) -> Self {
        let lower = exe.to_ascii_lowercase();
        let stem = lower
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(lower.as_str())
            .split('.')
            .next()
            .unwrap_or(lower.as_str());
        if stem.contains("powershell") || stem == "pwsh" {
            Self::Powershell
        } else if stem == "wt" || stem.contains("windowsterminal") {
            Self::WindowsTerminal
        } else {
            Self::Cmd
        }
    }
}

/// 存储设备级别设置，保存在本地 `~/.cc-switch/settings.json`，不随数据库同步。
/// 这确保了云同步场景下多设备可以独立运作。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    // ===== 设备级 UI 设置 =====
    #[serde(default = "default_show_in_tray")]
    pub show_in_tray: bool,
    #[serde(default = "default_tray_menu_on_left_click")]
    pub tray_menu_on_left_click: bool,
    /// 103：全局页面过渡动画开关（默认启用；关闭时页面进入/退出即时显示）
    #[serde(default = "default_page_animations")]
    pub page_animations: bool,
    /// 188：页面动画速度倍率（0=等同关闭，0.33–10.00；缺失或非法值由前端归一化为 1.0）
    #[serde(default = "default_page_animation_speed")]
    pub page_animation_speed: f64,
    #[serde(default = "default_minimize_to_tray_on_close")]
    pub minimize_to_tray_on_close: bool,
    #[serde(default)]
    pub use_app_window_controls: bool,
    /// 是否启用 Claude 插件联动
    #[serde(default)]
    pub enable_claude_plugin_integration: bool,
    /// 是否跳过 Claude Code 初次安装确认
    #[serde(default)]
    pub skip_claude_onboarding: bool,
    /// 是否开机自启
    #[serde(default)]
    pub launch_on_startup: bool,
    /// 静默启动（程序启动时不显示主窗口，仅托盘运行）
    #[serde(default)]
    pub silent_startup: bool,
    /// 是否在主页面启用本地代理功能（默认关闭）
    #[serde(default)]
    pub enable_local_proxy: bool,
    /// User has confirmed the local proxy first-run notice
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_confirmed: Option<bool>,
    /// User has confirmed the usage query first-run notice
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_confirmed: Option<bool>,
    /// User has confirmed the stream check first-run notice
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream_check_confirmed: Option<bool>,
    /// Whether to show the failover toggle independently on the main page
    #[serde(default)]
    pub enable_failover_toggle: bool,
    /// User has confirmed the failover toggle first-run notice
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failover_confirmed: Option<bool>,
    /// User has confirmed the first-run welcome notice
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_run_notice_confirmed: Option<bool>,
    /// User has confirmed the common config first-run notice
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub common_config_confirmed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    // ===== 主页面显示的应用 =====
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_apps: Option<VisibleApps>,

    /// 「主页面显示」的自定义顺序(未设置时用默认规范顺序)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_order: Option<Vec<String>>,

    // ===== 设备级目录覆盖 =====
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_config_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_config_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gemini_config_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opencode_config_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub openclaw_config_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hermes_config_dir: Option<String>,

    // ===== 当前供应商 ID（设备级）=====
    /// 当前 Claude 供应商 ID（本地存储，优先于数据库 is_current）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_provider_claude: Option<String>,
    /// 当前 Claude Desktop 供应商 ID（本地存储，优先于数据库 is_current）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_provider_claude_desktop: Option<String>,
    /// 当前 Codex 供应商 ID（本地存储，优先于数据库 is_current）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_provider_codex: Option<String>,
    /// 当前 Gemini 供应商 ID（本地存储，优先于数据库 is_current）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_provider_gemini: Option<String>,
    /// 当前 OpenCode 供应商 ID（本地存储，对 OpenCode 可能无意义，但保持结构一致）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_provider_opencode: Option<String>,
    /// 当前 OpenClaw 供应商 ID（本地存储，对 OpenClaw 可能无意义，但保持结构一致）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_provider_openclaw: Option<String>,
    /// 当前 Hermes 供应商 ID（本地存储，保持结构一致）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_provider_hermes: Option<String>,

    // ===== Skill 同步设置 =====
    /// Skill 同步方式：auto（默认，优先 symlink）、symlink、copy
    #[serde(default)]
    pub skill_sync_method: SyncMethod,
    /// Skill 存储位置：cc_switch（默认）或 unified（~/.agents/skills/）

    // ===== WebDAV 同步设置 =====
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webdav_sync: Option<WebDavSyncSettings>,

    // ===== WebDAV 备份设置（旧版，保留向后兼容）=====
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webdav_backup: Option<serde_json::Value>,

    // ===== 备份策略设置 =====
    /// Auto-backup interval in hours (default 24, 0 = disabled)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_interval_hours: Option<u32>,
    /// Maximum number of backup files to retain (default 10)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_retain_count: Option<u32>,

    // ===== 终端设置 =====
    /// 首选终端应用（可选，默认使用系统默认终端）
    /// - macOS: "terminal" | "iterm2" | "warp" | "alacritty" | "kitty" | "ghostty" | "wezterm" | "kaku"
    /// - Windows: "cmd" | "powershell" | "wt" (Windows Terminal)
    /// - Linux: "gnome-terminal" | "konsole" | "xfce4-terminal" | "alacritty" | "kitty" | "ghostty"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_terminal: Option<String>,

    /// Windows 自定义终端可执行文件路径（可选）。设置后覆盖 `preferred_terminal`，
    /// 配合 `custom_terminal_protocol` 决定启动方式。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_terminal_exe: Option<String>,

    /// 自定义终端的启动协议。与 `custom_terminal_exe` 配套使用。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_terminal_protocol: Option<TerminalProtocol>,

    /// pi 模型画像目录自动检查更新（ADR 0015，默认开启）
    #[serde(default = "default_pi_profiles_auto_update")]
    pub pi_profiles_auto_update: bool,
}

fn default_show_in_tray() -> bool {
    true
}

fn default_page_animations() -> bool {
    true
}

fn default_pi_profiles_auto_update() -> bool {
    true
}

fn default_page_animation_speed() -> f64 {
    1.0
}

fn default_tray_menu_on_left_click() -> bool {
    true
}

fn default_minimize_to_tray_on_close() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            show_in_tray: true,
            tray_menu_on_left_click: true,
            page_animations: true,
            page_animation_speed: default_page_animation_speed(),
            minimize_to_tray_on_close: true,
            use_app_window_controls: false,
            enable_claude_plugin_integration: false,
            skip_claude_onboarding: false,
            launch_on_startup: false,
            silent_startup: false,
            enable_local_proxy: false,
            proxy_confirmed: None,
            usage_confirmed: None,
            stream_check_confirmed: None,
            enable_failover_toggle: false,
            failover_confirmed: None,
            first_run_notice_confirmed: None,
            common_config_confirmed: None,
            language: None,
            visible_apps: None,
            app_order: None,
            claude_config_dir: None,
            codex_config_dir: None,
            gemini_config_dir: None,
            opencode_config_dir: None,
            openclaw_config_dir: None,
            hermes_config_dir: None,
            current_provider_claude: None,
            current_provider_claude_desktop: None,
            current_provider_codex: None,
            current_provider_gemini: None,
            current_provider_opencode: None,
            current_provider_openclaw: None,
            current_provider_hermes: None,
            skill_sync_method: SyncMethod::default(),
            webdav_sync: None,
            webdav_backup: None,
            backup_interval_hours: None,
            backup_retain_count: None,
            preferred_terminal: None,
            custom_terminal_exe: None,
            custom_terminal_protocol: None,
            pi_profiles_auto_update: true,
        }
    }
}

impl AppSettings {
    fn settings_path() -> Option<PathBuf> {
        // 数据目录跟随程序位置(ADR 0011);保留 settings.json 用于旧版本迁移与无数据库场景
        Some(crate::config::get_app_config_dir().join("settings.json"))
    }

    fn normalize_paths(&mut self) {
        self.claude_config_dir = self
            .claude_config_dir
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        self.codex_config_dir = self
            .codex_config_dir
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        self.gemini_config_dir = self
            .gemini_config_dir
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        self.opencode_config_dir = self
            .opencode_config_dir
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        self.openclaw_config_dir = self
            .openclaw_config_dir
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        self.hermes_config_dir = self
            .hermes_config_dir
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        self.language = self
            .language
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| matches!(*s, "en" | "zh" | "ja"))
            .map(|s| s.to_string());

        if let Some(sync) = &mut self.webdav_sync {
            sync.normalize();
            if sync.is_empty() {
                self.webdav_sync = None;
            }
        }
    }

    fn load_from_file() -> Self {
        let Some(path) = Self::settings_path() else {
            return Self::default();
        };
        if let Ok(content) = fs::read_to_string(&path) {
            match serde_json::from_str::<AppSettings>(&content) {
                Ok(mut settings) => {
                    settings.normalize_paths();
                    settings
                }
                Err(err) => {
                    log::warn!(
                        "解析设置文件失败，将使用默认设置。路径: {}, 错误: {}",
                        path.display(),
                        err
                    );
                    Self::default()
                }
            }
        } else {
            Self::default()
        }
    }
}

fn save_settings_file(settings: &AppSettings) -> Result<(), AppError> {
    let mut normalized = settings.clone();
    normalized.normalize_paths();
    let Some(path) = AppSettings::settings_path() else {
        return Err(AppError::Config("无法获取用户主目录".to_string()));
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
    }

    let json = serde_json::to_string_pretty(&normalized)
        .map_err(|e| AppError::JsonSerialize { source: e })?;
    #[cfg(unix)]
    {
        use std::fs::OpenOptions;
        use std::os::unix::fs::OpenOptionsExt;

        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)
            .map_err(|e| AppError::io(&path, e))?;
        file.write_all(json.as_bytes())
            .map_err(|e| AppError::io(&path, e))?;
    }

    #[cfg(not(unix))]
    {
        fs::write(&path, json).map_err(|e| AppError::io(&path, e))?;
    }

    Ok(())
}

static SETTINGS_STORE: OnceLock<RwLock<AppSettings>> = OnceLock::new();

fn settings_store() -> &'static RwLock<AppSettings> {
    SETTINGS_STORE.get_or_init(|| RwLock::new(AppSettings::load_from_file()))
}

fn resolve_override_path(raw: &str) -> PathBuf {
    if raw == "~" {
        if let Some(home) = dirs::home_dir() {
            return home;
        }
    } else if let Some(stripped) = raw.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(stripped);
        }
    } else if let Some(stripped) = raw.strip_prefix("~\\") {
        if let Some(home) = dirs::home_dir() {
            return home.join(stripped);
        }
    }

    PathBuf::from(raw)
}

pub fn get_settings() -> AppSettings {
    settings_store()
        .read()
        .unwrap_or_else(|e| {
            log::warn!("设置锁已毒化，使用恢复值: {e}");
            e.into_inner()
        })
        .clone()
}

pub fn get_settings_for_frontend() -> AppSettings {
    let mut settings = get_settings();
    if let Some(sync) = &mut settings.webdav_sync {
        sync.password.clear();
    }
    settings.webdav_backup = None;
    settings
}

pub fn update_settings(mut new_settings: AppSettings) -> Result<(), AppError> {
    new_settings.normalize_paths();
    save_settings_file(&new_settings)?;

    let mut guard = settings_store().write().unwrap_or_else(|e| {
        log::warn!("设置锁已毒化，使用恢复值: {e}");
        e.into_inner()
    });
    *guard = new_settings;
    Ok(())
}

fn mutate_settings<F>(mutator: F) -> Result<(), AppError>
where
    F: FnOnce(&mut AppSettings),
{
    let mut guard = settings_store().write().unwrap_or_else(|e| {
        log::warn!("设置锁已毒化，使用恢复值: {e}");
        e.into_inner()
    });
    let mut next = guard.clone();
    mutator(&mut next);
    next.normalize_paths();
    save_settings_file(&next)?;
    *guard = next;
    Ok(())
}

/// 从文件重新加载设置到内存缓存
/// 用于导入配置等场景，确保内存缓存与文件同步
pub fn reload_settings() -> Result<(), AppError> {
    let fresh_settings = AppSettings::load_from_file();
    let mut guard = settings_store().write().unwrap_or_else(|e| {
        log::warn!("设置锁已毒化，使用恢复值: {e}");
        e.into_inner()
    });
    *guard = fresh_settings;
    Ok(())
}

pub fn get_claude_override_dir() -> Option<PathBuf> {
    let settings = settings_store().read().ok()?;
    settings
        .claude_config_dir
        .as_ref()
        .map(|p| resolve_override_path(p))
}

pub fn get_codex_override_dir() -> Option<PathBuf> {
    let settings = settings_store().read().ok()?;
    settings
        .codex_config_dir
        .as_ref()
        .map(|p| resolve_override_path(p))
}

pub fn get_gemini_override_dir() -> Option<PathBuf> {
    let settings = settings_store().read().ok()?;
    settings
        .gemini_config_dir
        .as_ref()
        .map(|p| resolve_override_path(p))
}

pub fn get_opencode_override_dir() -> Option<PathBuf> {
    let settings = settings_store().read().ok()?;
    settings
        .opencode_config_dir
        .as_ref()
        .map(|p| resolve_override_path(p))
}

pub fn get_openclaw_override_dir() -> Option<PathBuf> {
    let settings = settings_store().read().ok()?;
    settings
        .openclaw_config_dir
        .as_ref()
        .map(|p| resolve_override_path(p))
}

pub fn get_hermes_override_dir() -> Option<PathBuf> {
    let settings = settings_store().read().ok()?;
    settings
        .hermes_config_dir
        .as_ref()
        .map(|p| resolve_override_path(p))
}

// ===== 当前供应商管理函数 =====

/// 获取指定应用类型的当前供应商 ID（从本地 settings 读取）
///
/// 这是设备级别的设置，不随数据库同步。
/// 如果本地没有设置，调用者应该 fallback 到数据库的 `is_current` 字段。
pub fn get_current_provider(app_type: &AppType) -> Option<String> {
    let settings = settings_store().read().ok()?;
    match app_type {
        AppType::Claude => settings.current_provider_claude.clone(),
        AppType::ClaudeDesktop => settings.current_provider_claude_desktop.clone(),
        AppType::Codex => settings.current_provider_codex.clone(),
        AppType::Gemini => settings.current_provider_gemini.clone(),
        AppType::OpenCode => settings.current_provider_opencode.clone(),
        AppType::OpenClaw => settings.current_provider_openclaw.clone(),
        AppType::Hermes => settings.current_provider_hermes.clone(),
    }
}

/// 设置指定应用类型的当前供应商 ID（保存到本地 settings）
///
/// 这是设备级别的设置，不随数据库同步。
/// 传入 `None` 会清除当前供应商设置。
pub fn set_current_provider(app_type: &AppType, id: Option<&str>) -> Result<(), AppError> {
    let id_owned = id.map(|s| s.to_string());
    mutate_settings(|settings| match app_type {
        AppType::Claude => settings.current_provider_claude = id_owned.clone(),
        AppType::ClaudeDesktop => settings.current_provider_claude_desktop = id_owned.clone(),
        AppType::Codex => settings.current_provider_codex = id_owned.clone(),
        AppType::Gemini => settings.current_provider_gemini = id_owned.clone(),
        AppType::OpenCode => settings.current_provider_opencode = id_owned.clone(),
        AppType::OpenClaw => settings.current_provider_openclaw = id_owned.clone(),
        AppType::Hermes => settings.current_provider_hermes = id_owned.clone(),
    })
}

/// 获取有效的当前供应商 ID（验证存在性）
///
/// 逻辑：
/// 1. 从本地 settings 读取当前供应商 ID
/// 2. 验证该 ID 在数据库中存在
/// 3. 如果不存在则清理本地 settings，fallback 到数据库的 is_current
///
/// 这确保了返回的 ID 一定是有效的（在数据库中存在）。
/// 多设备云同步场景下，配置导入后本地 ID 可能失效，此函数会自动修复。
pub fn get_effective_current_provider(
    db: &crate::database::Database,
    app_type: &AppType,
) -> Result<Option<String>, AppError> {
    // 1. 从本地 settings 读取
    if let Some(local_id) = get_current_provider(app_type) {
        // 2. 验证该 ID 在数据库中存在
        let providers = db.get_all_providers(app_type.as_str())?;
        if providers.contains_key(&local_id) {
            // 存在，直接返回
            return Ok(Some(local_id));
        }

        // 3. 不存在，清理本地 settings
        log::warn!(
            "本地 settings 中的供应商 {} ({}) 在数据库中不存在，将清理并 fallback 到数据库",
            local_id,
            app_type.as_str()
        );
        let _ = set_current_provider(app_type, None);
    }

    // Fallback 到数据库的 is_current
    db.get_current_provider(app_type.as_str())
}

// ===== Skill 同步方式管理函数 =====

/// 获取 Skill 同步方式配置
pub fn get_skill_sync_method() -> SyncMethod {
    settings_store()
        .read()
        .unwrap_or_else(|e| {
            log::warn!("设置锁已毒化，使用恢复值: {e}");
            e.into_inner()
        })
        .skill_sync_method
}

// ===== 备份策略管理函数 =====

/// Get the effective auto-backup interval in hours (default 24)
pub fn effective_backup_interval_hours() -> u32 {
    settings_store()
        .read()
        .unwrap_or_else(|e| {
            log::warn!("设置锁已毒化，使用恢复值: {e}");
            e.into_inner()
        })
        .backup_interval_hours
        .unwrap_or(24)
}

/// Get the effective backup retain count (default 10, minimum 1)
pub fn effective_backup_retain_count() -> usize {
    settings_store()
        .read()
        .unwrap_or_else(|e| {
            log::warn!("设置锁已毒化，使用恢复值: {e}");
            e.into_inner()
        })
        .backup_retain_count
        .map(|n| (n as usize).max(1))
        .unwrap_or(10)
}

// ===== 终端设置管理函数 =====

/// 获取首选终端应用
pub fn get_preferred_terminal() -> Option<String> {
    settings_store()
        .read()
        .unwrap_or_else(|e| {
            log::warn!("设置锁已毒化，使用恢复值: {e}");
            e.into_inner()
        })
        .preferred_terminal
        .clone()
}

/// 校验自定义终端可执行文件路径。返回 `Ok(None)` 表示未设置（空），
/// `Ok(Some(canonical))` 表示通过校验的规范化路径，`Err` 表示不存在或后缀非法。
/// 仅校验路径形态与文件是否存在，不执行也不判断终端能否启动。
pub fn validate_custom_terminal_exe(raw: &str) -> Result<Option<std::path::PathBuf>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let path = std::path::Path::new(trimmed);
    if !path.exists() {
        return Err(AppError::Message(format!(
            "自定义终端可执行文件不存在: {}",
            path.display()
        )));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    #[cfg(target_os = "windows")]
    let allowed = ["exe", "bat", "cmd"];
    #[cfg(not(target_os = "windows"))]
    let allowed = [];
    if !allowed.is_empty() && !allowed.contains(&ext.as_str()) {
        return Err(AppError::Message(format!(
            "可执行文件后缀不合法 (.{}), 允许: {}",
            ext,
            allowed.join(", ")
        )));
    }
    Ok(Some(path.to_path_buf()))
}

/// 读取自定义终端可执行文件（设备级，设置后覆盖 `preferred_terminal`）。
pub fn get_custom_terminal_exe() -> Option<String> {
    settings_store()
        .read()
        .unwrap_or_else(|e| {
            log::warn!("设置锁已毒化，使用恢复值: {e}");
            e.into_inner()
        })
        .custom_terminal_exe
        .clone()
        .filter(|s| !s.trim().is_empty())
}

/// 读取自定义终端的启动协议（设备级）。
pub fn get_custom_terminal_protocol() -> Option<TerminalProtocol> {
    settings_store()
        .read()
        .unwrap_or_else(|e| {
            log::warn!("设置锁已毒化，使用恢复值: {e}");
            e.into_inner()
        })
        .custom_terminal_protocol
}

// ===== WebDAV 同步设置管理函数 =====

/// 获取 WebDAV 同步设置
pub fn get_webdav_sync_settings() -> Option<WebDavSyncSettings> {
    settings_store().read().ok()?.webdav_sync.clone()
}

/// 保存 WebDAV 同步设置
pub fn set_webdav_sync_settings(settings: Option<WebDavSyncSettings>) -> Result<(), AppError> {
    mutate_settings(|current| {
        current.webdav_sync = settings;
    })
}

/// 仅更新 WebDAV 同步状态，避免覆写 credentials/root/profile 等字段
pub fn update_webdav_sync_status(status: WebDavSyncStatus) -> Result<(), AppError> {
    mutate_settings(|current| {
        if let Some(sync) = current.webdav_sync.as_mut() {
            sync.status = status;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_config::AppType;

    #[test]
    fn settings_file_lives_in_the_program_relative_data_dir() {
        // ADR 0011:settings.json 也必须落在数据目录内,而不是写死主目录
        let path = AppSettings::settings_path().expect("settings path");
        assert_eq!(
            path,
            crate::config::get_app_config_dir().join("settings.json")
        );
    }

    #[test]
    fn pi_profiles_auto_update_defaults_to_true_for_old_files() {
        // ADR 0015：旧配置文件缺该键时按开启处理
        let parsed: AppSettings =
            serde_json::from_str("{\"showInTray\":true}").expect("deserialize minimal");
        assert!(parsed.pi_profiles_auto_update);

        let mut settings = AppSettings::default();
        settings.pi_profiles_auto_update = false;
        let json = serde_json::to_string(&settings).expect("serialize");
        assert!(json.contains("\"piProfilesAutoUpdate\":false"));
        let parsed: AppSettings = serde_json::from_str(&json).expect("deserialize");
        assert!(!parsed.pi_profiles_auto_update);
    }

    #[test]
    fn page_animation_speed_defaults_and_round_trips() {
        // 188：缺失键回落 1.0；存储值原样往返（前端负责归一化）
        let parsed: AppSettings =
            serde_json::from_str("{\"showInTray\":true}").expect("deserialize minimal");
        assert_eq!(parsed.page_animation_speed, 1.0);

        let mut settings = AppSettings::default();
        settings.page_animation_speed = 2.5;
        let json = serde_json::to_string(&settings).expect("serialize");
        assert!(json.contains("\"pageAnimationSpeed\":2.5"));
        let parsed: AppSettings = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.page_animation_speed, 2.5);
    }

    #[test]
    fn app_order_round_trips_through_settings_json() {
        let mut settings = AppSettings::default();
        settings.app_order = Some(vec![
            "pi".to_string(),
            "claude".to_string(),
            "codex".to_string(),
        ]);

        let json = serde_json::to_string(&settings).expect("serialize");
        assert!(json.contains("appOrder"));

        let parsed: AppSettings = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(
            parsed.app_order,
            Some(vec![
                "pi".to_string(),
                "claude".to_string(),
                "codex".to_string()
            ])
        );
    }

    #[test]
    fn app_order_is_absent_in_old_settings_files() {
        let parsed: AppSettings =
            serde_json::from_value(serde_json::json!({ "showInTray": true })).expect("deserialize");
        assert_eq!(parsed.app_order, None);
    }

    #[test]
    fn visible_apps_old_settings_default_claude_desktop_visible() {
        let visible: VisibleApps = serde_json::from_value(serde_json::json!({
            "claude": true,
            "codex": true,
            "gemini": true,
            "opencode": true,
            "openclaw": true,
            "hermes": true
        }))
        .expect("visible apps");

        assert!(visible.is_visible(&AppType::ClaudeDesktop));
    }

    #[test]
    fn visible_apps_accepts_claude_desktop_aliases() {
        let visible: VisibleApps = serde_json::from_value(serde_json::json!({
            "claude": true,
            "claudeDesktop": false,
            "codex": true,
            "gemini": true,
            "opencode": true,
            "openclaw": true,
            "hermes": true
        }))
        .expect("visible apps");

        assert!(!visible.is_visible(&AppType::ClaudeDesktop));
    }

    #[test]
    fn fresh_settings_default_tray_left_click_quick_show_on() {
        // 127: 全新安装默认开启「快速显示」——左键直接打开主窗口。
        let settings: AppSettings = serde_json::from_value(serde_json::json!({
            "showInTray": true,
            "minimizeToTrayOnClose": true
        }))
        .expect("fresh settings");

        assert!(settings.tray_menu_on_left_click);
    }

    #[test]
    fn explicitly_saved_tray_left_click_preference_is_preserved() {
        // 用户曾经显式保存过该偏好时，新默认值不得改写它。
        let settings: AppSettings = serde_json::from_value(serde_json::json!({
            "showInTray": true,
            "minimizeToTrayOnClose": true,
            "trayMenuOnLeftClick": true
        }))
        .expect("explicit preference");

        assert!(settings.tray_menu_on_left_click);
    }

    #[test]
    fn struct_default_tray_left_click_quick_show_on() {
        // `AppSettings::default()` 与全新反序列化结果一致：快速显示默认开启。
        assert!(AppSettings::default().tray_menu_on_left_click);
    }

    #[test]
    fn custom_terminal_fields_default_to_none() {
        let s = AppSettings::default();
        assert!(s.custom_terminal_exe.is_none());
        assert!(s.custom_terminal_protocol.is_none());
    }

    #[test]
    fn custom_terminal_settings_round_trip_through_json() {
        let s: AppSettings = serde_json::from_value(serde_json::json!({
            "customTerminalExe": "C:\\Tools\\wt.exe",
            "customTerminalProtocol": "windowsTerminal"
        }))
        .expect("settings");
        assert_eq!(s.custom_terminal_exe.as_deref(), Some("C:\\Tools\\wt.exe"));
        assert_eq!(
            s.custom_terminal_protocol,
            Some(TerminalProtocol::WindowsTerminal)
        );

        // 序列化往返保持 camelCase
        let back = serde_json::to_value(&s).unwrap();
        assert_eq!(back["customTerminalProtocol"], "windowsTerminal");
    }

    #[test]
    fn protocol_recommend_from_exe_name_powershell() {
        assert_eq!(
            TerminalProtocol::recommend_from_exe_name("C:\\Program Files\\PowerShell\\pwsh.exe"),
            TerminalProtocol::Powershell
        );
        assert_eq!(
            TerminalProtocol::recommend_from_exe_name("powershell.exe"),
            TerminalProtocol::Powershell
        );
    }

    #[test]
    fn protocol_recommend_from_exe_name_windows_terminal() {
        assert_eq!(
            TerminalProtocol::recommend_from_exe_name("wt.exe"),
            TerminalProtocol::WindowsTerminal
        );
        assert_eq!(
            TerminalProtocol::recommend_from_exe_name(
                "C:\\AppData\\Local\\Microsoft\\WindowsTerminal\\Windowsterminal.exe"
            ),
            TerminalProtocol::WindowsTerminal
        );
    }

    #[test]
    fn protocol_recommend_from_exe_name_defaults_to_cmd() {
        // 未知 / cmd 类可执行文件 → Cmd
        assert_eq!(
            TerminalProtocol::recommend_from_exe_name("C:\\custom\\my-term.exe"),
            TerminalProtocol::Cmd
        );
        assert_eq!(
            TerminalProtocol::recommend_from_exe_name("cmd.exe"),
            TerminalProtocol::Cmd
        );
    }

    #[test]
    fn validate_custom_terminal_exe_rejects_missing_file() {
        // 指向不存在路径 → 错误，且不包含具体内容语义。
        let result = validate_custom_terminal_exe("C:\\definitely\\missing.exe");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("自定义终端可执行文件不存在"));
    }

    #[test]
    fn validate_custom_terminal_exe_rejects_wrong_extension() {
        // 后缀不是可执行后缀 → 拒绝。用一个存在但不是 .exe/.bat/.cmd 的文件。
        let dir =
            std::env::temp_dir().join(format!("cc_switch_term_bad_{}.txt", std::process::id()));
        std::fs::write(&dir, b"x").unwrap();
        let result = validate_custom_terminal_exe(dir.to_string_lossy().as_ref());
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("可执行文件"), "unexpected msg: {msg}");
    }

    #[test]
    fn validate_custom_terminal_exe_accepts_existing_exe() {
        // Windows 上的 cmd.exe 一定存在。
        let exe = std::env::var("WINDIR")
            .map(|w| format!("{w}\\System32\\cmd.exe"))
            .unwrap_or_else(|_| "/usr/bin/true".to_string());
        if !std::path::Path::new(&exe).exists() {
            return; // 非 Windows 环境跳过
        }
        let result = validate_custom_terminal_exe(&exe);
        assert!(result.is_ok(), "expected ok for {exe}: {result:?}");
    }

    #[test]
    fn validate_custom_terminal_exe_accepts_empty_as_none() {
        // 空字符串表示“未设置”，不应报错。
        assert!(validate_custom_terminal_exe("").is_ok());
        assert!(validate_custom_terminal_exe("").unwrap().is_none());
    }
}
