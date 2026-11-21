//! 磁盘发现
//!
//! Skills 的真相来源是各应用的实际配置位置与共享 Skill 位置，而不是 Lite 数据库。
//! 数据库只保留安装来源、备注等辅助元数据。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::app_config::AppType;
use crate::services::skill::SkillService;

/// 参与 Skill 发现的应用。OpenClaw 无稳定格式，Claude Desktop 不管理 Skill，均不在范围内。
const SKILL_APPS: [AppType; 5] = [
    AppType::Claude,
    AppType::Codex,
    AppType::Gemini,
    AppType::OpenCode,
    AppType::Hermes,
];

/// 共享 Skill 位置的标识
pub const SHARED_SKILL_LOCATION_ID: &str = "shared";

/// Skill 的磁盘位置：某个应用自有目录，或与其平级的共享 Skill 位置
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum SkillLocation {
    App(AppType),
    Shared,
}

impl SkillLocation {
    pub fn id(&self) -> String {
        match self {
            SkillLocation::App(app) => app.as_str().to_string(),
            SkillLocation::Shared => SHARED_SKILL_LOCATION_ID.to_string(),
        }
    }
}

impl From<SkillLocation> for String {
    fn from(value: SkillLocation) -> Self {
        value.id()
    }
}

impl TryFrom<String> for SkillLocation {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        if value == SHARED_SKILL_LOCATION_ID {
            return Ok(SkillLocation::Shared);
        }
        SKILL_APPS
            .iter()
            .find(|app| app.as_str() == value)
            .map(|app| SkillLocation::App(app.clone()))
            .ok_or_else(|| format!("unknown skill location: {value}"))
    }
}

/// 一个磁盘发现项：某个位置上实际存在的 Skill
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredSkill {
    pub location: SkillLocation,
    /// 所在目录名
    pub directory: String,
    /// 实际路径
    pub path: PathBuf,
    /// 是否为符号链接
    pub is_symlink: bool,
    /// 符号链接指向的外部目标
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_target: Option<PathBuf>,
    /// 内容哈希，与目录名无关
    pub content_hash: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// 内容一致的发现项聚合成的变体
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillVariant {
    pub content_hash: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 该变体在磁盘上的全部实例
    pub instances: Vec<DiscoveredSkill>,
    /// 各实例使用过的目录名（去重后按字典序）
    pub directories: Vec<String>,
    /// 同一内容出现在不同目录名下
    pub has_directory_difference: bool,
}

/// 参与发现的全部 Skill 位置及其目录。目录不存在时视为空，不创建。
pub fn skill_locations() -> Result<Vec<(SkillLocation, PathBuf)>> {
    let mut locations = Vec::with_capacity(SKILL_APPS.len() + 1);
    for app in SKILL_APPS {
        let dir = SkillService::get_app_skills_dir(&app)?;
        locations.push((SkillLocation::App(app), dir));
    }
    locations.push((SkillLocation::Shared, shared_skill_dir()));
    Ok(locations)
}

/// 共享 Skill 位置：`~/.agents/skills`
pub fn shared_skill_dir() -> PathBuf {
    crate::config::get_home_dir().join(".agents").join("skills")
}

/// 读取全部位置上的 Skill 磁盘发现项
pub fn discover_skills() -> Result<Vec<DiscoveredSkill>> {
    let mut discovered = Vec::new();
    for (location, dir) in skill_locations()? {
        collect_skills_in(&location, &dir, &mut discovered)?;
    }
    discovered
        .sort_by(|a, b| (a.location.id(), &a.directory).cmp(&(b.location.id(), &b.directory)));
    Ok(discovered)
}

fn collect_skills_in(
    location: &SkillLocation,
    dir: &Path,
    out: &mut Vec<DiscoveredSkill>,
) -> Result<()> {
    // 不存在的目录视为空，绝不因扫描而创建
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let skill_md = path.join("SKILL.md");
        if !skill_md.exists() {
            continue;
        }

        let directory = entry.file_name().to_string_lossy().to_string();
        let (name, description) = SkillService::read_skill_name_desc(&skill_md, &directory);
        let content_hash = SkillService::compute_dir_hash(&path)?;
        let is_symlink = fs::symlink_metadata(&path)
            .map(|meta| meta.file_type().is_symlink())
            .unwrap_or(false);
        let link_target = if is_symlink {
            fs::read_link(&path).ok()
        } else {
            None
        };

        out.push(DiscoveredSkill {
            location: location.clone(),
            directory,
            path,
            is_symlink,
            link_target,
            content_hash,
            name,
            description,
        });
    }

    Ok(())
}

/// 按内容哈希聚合发现项。同名但内容不同的项保持为独立变体。
pub fn aggregate_skills(discovered: Vec<DiscoveredSkill>) -> Vec<SkillVariant> {
    let mut grouped: BTreeMap<String, Vec<DiscoveredSkill>> = BTreeMap::new();
    for item in discovered {
        grouped
            .entry(item.content_hash.clone())
            .or_default()
            .push(item);
    }

    grouped
        .into_iter()
        .map(|(content_hash, instances)| {
            let mut directories: Vec<String> =
                instances.iter().map(|i| i.directory.clone()).collect();
            directories.sort();
            directories.dedup();

            let first = &instances[0];
            SkillVariant {
                content_hash,
                name: first.name.clone(),
                description: first.description.clone(),
                has_directory_difference: directories.len() > 1,
                directories,
                instances,
            }
        })
        .collect()
}

// ========== 监听 ==========

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::error::AppError;

/// 轮询间隔：与全局提示词监听同样的"页面可见期间监听"模型，离开即停。
const POLL_INTERVAL: Duration = Duration::from_millis(300);

/// 廉价签名：只看条目名、大小与修改时间，避免每轮对全部内容做哈希。
fn discovery_signature() -> String {
    use sha2::{Digest, Sha256};

    let mut entries: Vec<String> = Vec::new();
    if let Ok(locations) = skill_locations() {
        for (location, dir) in locations {
            let Ok(read) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in read.flatten() {
                let path = entry.path();
                collect_signature_entries(&location.id(), &path, &mut entries);
            }
        }
    }
    entries.sort();

    let mut hasher = Sha256::new();
    for entry in entries {
        hasher.update(entry.as_bytes());
        hasher.update(b"\0");
    }
    format!("{:x}", hasher.finalize())
}

fn collect_signature_entries(location_id: &str, current: &Path, out: &mut Vec<String>) {
    let Ok(meta) = fs::symlink_metadata(current) else {
        return;
    };

    if meta.file_type().is_symlink() {
        let target = fs::read_link(current)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        out.push(format!("{location_id}|{}|link|{target}", current.display()));
        return;
    }

    if meta.is_dir() {
        let Ok(read) = fs::read_dir(current) else {
            return;
        };
        for entry in read.flatten() {
            collect_signature_entries(location_id, &entry.path(), out);
        }
        return;
    }

    let len = meta.len();
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    out.push(format!(
        "{location_id}|{}|{len}|{modified}",
        current.display()
    ));
}

/// Skill 磁盘发现监听器
///
/// 只在 Skills 页面可见期间存活；丢弃即停止，不在后台常驻扫描。
pub struct SkillDiscoveryWatcher {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// 轮询签名变化的公共实现，供 Skills 与 MCP 两个监听器复用
pub(crate) fn spawn_poll_watcher<S, F>(
    thread_name: &str,
    signature: S,
    on_change: F,
) -> std::result::Result<(Arc<AtomicBool>, JoinHandle<()>), AppError>
where
    S: Fn() -> String + Send + 'static,
    F: Fn() + Send + 'static,
{
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let mut previous = signature();

    let thread = std::thread::Builder::new()
        .name(thread_name.to_string())
        .spawn(move || {
            while !thread_stop.load(Ordering::Acquire) {
                std::thread::sleep(POLL_INTERVAL);
                if thread_stop.load(Ordering::Acquire) {
                    break;
                }
                let current = signature();
                if current != previous {
                    previous = current;
                    on_change();
                }
            }
        })
        .map_err(|error| AppError::Config(format!("Failed to start {thread_name}: {error}")))?;

    Ok((stop, thread))
}

impl SkillDiscoveryWatcher {
    pub fn watch<F>(on_change: F) -> std::result::Result<Self, AppError>
    where
        F: Fn() + Send + 'static,
    {
        let (stop, thread) =
            spawn_poll_watcher("skill-discovery-watch", discovery_signature, on_change)?;
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for SkillDiscoveryWatcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

// ========== MCP 磁盘发现 ==========

use serde_json::Value;

/// 参与 MCP 发现的应用。Claude Desktop 是次要兼容目标，OpenClaw 无稳定格式不纳入。
const MCP_APPS: [AppType; 6] = [
    AppType::Claude,
    AppType::Codex,
    AppType::Gemini,
    AppType::OpenCode,
    AppType::Hermes,
    AppType::ClaudeDesktop,
];

/// 一个 MCP 磁盘发现项：某个应用配置文件里实际存在的服务器条目
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredMcp {
    pub app: AppType,
    /// 服务器条目名，即该应用配置内的磁盘标识
    pub name: String,
    /// 承载该条目的配置文件路径
    pub config_path: PathBuf,
    /// 服务器定义的内容哈希
    pub content_hash: String,
    /// 原样保留的服务器定义，不做字段裁剪
    pub server: Value,
}

/// 名称与内容都一致的 MCP 发现项聚合成的变体
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpVariant {
    pub name: String,
    pub content_hash: String,
    pub instances: Vec<DiscoveredMcp>,
}

/// ADR-0013：语义规范化——所有对象键按字典序重排，使哈希与键序无关。
fn normalize_mcp_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: std::collections::BTreeMap<&String, &Value> = map.iter().collect();
            let mut out = serde_json::Map::new();
            for (k, v) in sorted {
                out.insert(k.clone(), normalize_mcp_value(v));
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(normalize_mcp_value).collect()),
        _ => value.clone(),
    }
}

/// ADR-0013：MCP 服务器定义的规范化语义形态。
/// 剥离 UI 辅助字段（enabled/source），`type` 由 command/url 重新推导
/// （command 非空 → stdio；仅 url → 原 sse 保留、其余 → http）。
/// 同一逻辑服务器在 Claude(JSON) 与 Codex(TOML) 的格式差异不再产生新变体。
/// ADR-0013：规范化结果同时用于磁盘直行写入与行内副本建档。
pub(crate) fn normalize_mcp_spec(value: &Value) -> Value {
    let Some(obj) = value.as_object() else {
        return normalize_mcp_value(value);
    };
    let mut stripped = serde_json::Map::new();
    for (k, v) in obj {
        if k == "enabled" || k == "source" || k == "type" {
            continue;
        }
        stripped.insert(k.clone(), v.clone());
    }
    let has_command = stripped
        .get("command")
        .and_then(Value::as_str)
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let has_url = stripped
        .get("url")
        .and_then(Value::as_str)
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let original_type = obj.get("type").and_then(Value::as_str);
    if has_command {
        stripped.insert("type".into(), Value::String("stdio".into()));
    } else if has_url {
        let ty = if original_type == Some("sse") {
            "sse"
        } else {
            "http"
        };
        stripped.insert("type".into(), Value::String(ty.into()));
    } else if let Some(t) = original_type {
        stripped.insert("type".into(), Value::String(t.into()));
    }
    normalize_mcp_value(&Value::Object(stripped))
}

fn hash_server(value: &Value) -> String {
    use sha2::{Digest, Sha256};
    let canonical = serde_json::to_string(&normalize_mcp_spec(value)).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// 读取全部应用配置里的 MCP 磁盘发现项。缺失文件视为空，不创建。
pub fn discover_mcp() -> Result<Vec<DiscoveredMcp>> {
    let mut discovered = Vec::new();
    for app in MCP_APPS {
        let Some((config_path, servers)) = read_app_mcp_servers(&app) else {
            continue;
        };
        for (name, server) in servers {
            discovered.push(DiscoveredMcp {
                app: app.clone(),
                content_hash: hash_server(&server),
                name,
                config_path: config_path.clone(),
                server,
            });
        }
    }
    discovered.sort_by(|a, b| (a.app.as_str(), &a.name).cmp(&(b.app.as_str(), &b.name)));
    Ok(discovered)
}

/// 按「条目名 + 内容」聚合。同名不同内容是必须保留的独立变体。
pub fn aggregate_mcp(discovered: Vec<DiscoveredMcp>) -> Vec<McpVariant> {
    let mut grouped: BTreeMap<(String, String), Vec<DiscoveredMcp>> = BTreeMap::new();
    for item in discovered {
        grouped
            .entry((item.name.clone(), item.content_hash.clone()))
            .or_default()
            .push(item);
    }

    grouped
        .into_iter()
        .map(|((name, content_hash), instances)| McpVariant {
            name,
            content_hash,
            instances,
        })
        .collect()
}

type McpServerEntries = Vec<(String, Value)>;

fn entries_from_object(value: &Value, key: &str) -> McpServerEntries {
    value
        .get(key)
        .and_then(|servers| servers.as_object())
        .map(|map| {
            map.iter()
                .map(|(name, server)| (name.clone(), server.clone()))
                .collect()
        })
        .unwrap_or_default()
}

fn read_json_file(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub(crate) fn read_app_mcp_servers(app: &AppType) -> Option<(PathBuf, McpServerEntries)> {
    match app {
        AppType::Claude => {
            let path = crate::config::get_home_dir().join(".claude.json");
            let value = read_json_file(&path)?;
            Some((path, entries_from_object(&value, "mcpServers")))
        }
        AppType::Gemini => {
            let path = crate::gemini_config::get_gemini_settings_path();
            let value = read_json_file(&path)?;
            Some((path, entries_from_object(&value, "mcpServers")))
        }
        AppType::Codex => {
            let path = crate::codex_config::get_codex_config_path();
            let text = fs::read_to_string(&path).ok()?;
            let value: Value = toml::from_str::<toml::Value>(&text)
                .ok()
                .and_then(|v| serde_json::to_value(v).ok())?;
            Some((path, entries_from_object(&value, "mcp_servers")))
        }
        AppType::OpenCode => {
            let path = crate::opencode_config::get_opencode_config_path();
            let value = read_json_file(&path)?;
            Some((path, entries_from_object(&value, "mcp")))
        }
        AppType::Hermes => {
            let path = crate::hermes_config::get_hermes_config_path();
            let text = fs::read_to_string(&path).ok()?;
            let value: Value = serde_yaml::from_str::<serde_yaml::Value>(&text)
                .ok()
                .and_then(|v| serde_json::to_value(v).ok())?;
            Some((path, entries_from_object(&value, "mcpServers")))
        }
        AppType::ClaudeDesktop => {
            let path = claude_desktop_mcp_path()?;
            let value = read_json_file(&path)?;
            Some((path, entries_from_object(&value, "mcpServers")))
        }
        AppType::OpenClaw => None,
    }
}

/// Claude Desktop 只是兼容性边缘目标：解析不出路径时安静跳过。
fn claude_desktop_mcp_path() -> Option<PathBuf> {
    let dir = crate::config::get_home_dir()
        .join("AppData")
        .join("Roaming")
        .join("Claude");
    let path = dir.join("claude_desktop_config.json");
    path.exists().then_some(path)
}

/// MCP 配置文件的廉价签名：只看大小与修改时间
fn mcp_signature() -> String {
    use sha2::{Digest, Sha256};

    let mut entries: Vec<String> = Vec::new();
    for app in MCP_APPS {
        let Some((path, _)) = read_app_mcp_servers(&app) else {
            continue;
        };
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        entries.push(format!(
            "{}|{}|{}|{modified}",
            app.as_str(),
            path.display(),
            meta.len()
        ));
    }
    entries.sort();

    let mut hasher = Sha256::new();
    for entry in entries {
        hasher.update(entry.as_bytes());
        hasher.update(b" ");
    }
    format!("{:x}", hasher.finalize())
}

/// MCP 磁盘发现监听器：与 Skills 同一模型，页面可见期间存活，丢弃即停。
pub struct McpDiscoveryWatcher {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl McpDiscoveryWatcher {
    pub fn watch<F>(on_change: F) -> std::result::Result<Self, AppError>
    where
        F: Fn() + Send + 'static,
    {
        let (stop, thread) = spawn_poll_watcher("mcp-discovery-watch", mcp_signature, on_change)?;
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for McpDiscoveryWatcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

// ========== 097：语义规范化聚合测试（ADR-0013）==========

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn item(app: AppType, name: &str, server: Value) -> DiscoveredMcp {
        DiscoveredMcp {
            app,
            name: name.to_string(),
            config_path: PathBuf::from("/tmp/cfg"),
            content_hash: hash_server(&server),
            server,
        }
    }

    #[test]
    fn same_logical_server_across_claude_json_and_codex_toml_aggregates() {
        // Claude（JSON）惯用显式 type；Codex TOML 读回通常没有 type 字段
        let claude = item(
            AppType::Claude,
            "context7",
            json!({
                "type": "stdio",
                "command": "npx",
                "args": ["-y", "@upstash/context7-mcp"],
                "env": { "KEY": "v" }
            }),
        );
        let codex = item(
            AppType::Codex,
            "context7",
            json!({
                "command": "npx",
                "args": ["-y", "@upstash/context7-mcp"],
                "env": { "KEY": "v" }
            }),
        );

        let variants = aggregate_mcp(vec![claude, codex]);

        assert_eq!(
            variants.len(),
            1,
            "同一逻辑服务器不得被格式差异拆成两个变体"
        );
        assert_eq!(variants[0].instances.len(), 2);
    }

    #[test]
    fn key_order_and_ui_auxiliary_fields_do_not_split_variants() {
        let a = item(
            AppType::Claude,
            "t",
            json!({"command": "npx", "args": ["x"], "enabled": true}),
        );
        let b = item(
            AppType::Gemini,
            "t",
            json!({"args": ["x"], "command": "npx", "source": "ui"}),
        );

        assert_eq!(aggregate_mcp(vec![a, b]).len(), 1);
    }

    #[test]
    fn genuinely_different_content_stays_separate_variants() {
        let a = item(
            AppType::Claude,
            "tavily",
            json!({"command": "npx", "env": {"K": "1"}}),
        );
        let b = item(
            AppType::Codex,
            "tavily",
            json!({"command": "npx", "env": {"K": "2"}}),
        );

        let variants = aggregate_mcp(vec![a, b]);
        assert_eq!(
            variants.len(),
            2,
            "规范化后仍不同的同名项是必须保留的独立变体"
        );
    }

    #[test]
    fn url_only_inferred_http_matches_explicit_http() {
        let a = item(
            AppType::Claude,
            "tavily",
            json!({"type": "http", "url": "https://x"}),
        );
        let b = item(AppType::Codex, "tavily", json!({"url": "https://x"}));

        assert_eq!(aggregate_mcp(vec![a, b]).len(), 1);
    }

    #[test]
    fn sse_is_preserved_and_distinct_from_inferred_http() {
        let a = item(
            AppType::Claude,
            "s",
            json!({"type": "sse", "url": "https://x"}),
        );
        let b = item(AppType::Codex, "s", json!({"url": "https://x"}));

        assert_eq!(aggregate_mcp(vec![a, b]).len(), 2);
    }
}
