//! Pi 模型画像目录：远端上游 + 本机缓存 + 内置种子（ADR 0015，契约见
//! `.docs/spec/pi-profile-catalog-remote.md`）。
//!
//! 生效顺序：本机缓存 → 内置种子。远端只参与刷新缓存，不参与运行时读取。
//! 表格语义（收录规则、匹配语义、token 归一）仍以 ADR 0012 为准。

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::config::atomic_write;
use crate::data_dir;

/// 本机缓存文件名（落在 K Switch 数据目录）
pub const CATALOG_FILE_NAME: &str = "pi-model-profiles.md";
/// 本机缓存元数据文件名
pub const CATALOG_META_FILE_NAME: &str = "pi-model-profiles.meta.json";
/// 客户端已知的目录 schema 版本；远端更高时拒绝采用
pub const KNOWN_SCHEMA: u32 = 1;

/// 主远端地址
pub const PRIMARY_URL: &str =
    "https://raw.githubusercontent.com/Sakyvo/k-switch-data/main/catalog/pi-model-profiles.md";
/// 回退地址（jsDelivr 镜像）
pub const FALLBACK_URL: &str =
    "https://cdn.jsdelivr.net/gh/Sakyvo/k-switch-data@main/catalog/pi-model-profiles.md";
/// 单次请求超时
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/// 自动检查窗口
const AUTO_CHECK_WINDOW_HOURS: i64 = 24;

/// 内置种子：随安装包发布，是网络与远端都不可用时的兜底
pub const SEED_MARKDOWN: &str = include_str!("../pi-model-profiles.md");

const THINKING_LEVELS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
const DEFAULT_ROW_KEYWORD: &str = "通用设置";
const FALLBACK_CONTEXT_WINDOW: i64 = 1_048_576;
const FALLBACK_MAX_TOKENS: i64 = 131_072;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogSource {
    Builtin,
    Remote,
}

impl CatalogSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Builtin => "builtin",
            Self::Remote => "remote",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileEntry {
    pub keyword: String,
    pub context_window: Option<i64>,
    pub max_tokens: Option<i64>,
    pub thinking: Option<Vec<(String, String)>>,
    pub text_only: bool,
}

impl ProfileEntry {
    pub(crate) fn thinking_target(&self, level: &str) -> Option<&str> {
        self.thinking
            .as_ref()
            .and_then(|pairs| pairs.iter().find(|(k, _)| k == level))
            .map(|(_, v)| v.as_str())
    }
}

/// 一份已校验的目录
#[derive(Debug, Clone)]
pub struct Catalog {
    pub entries: Vec<ProfileEntry>,
    /// 原始 markdown（关于页子页渲染表格用）
    pub markdown: String,
    pub source: CatalogSource,
    pub schema: u32,
    pub updated: Option<String>,
}

impl Catalog {
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}

/// 生效状态：目录 + 最近一次失败原因 + 上次成功拉取时间
#[derive(Debug, Clone)]
pub struct CatalogState {
    pub catalog: Arc<Catalog>,
    pub error: Option<String>,
    pub last_fetched_at: Option<String>,
}

/// 缓存元数据（`pi-model-profiles.meta.json`）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogMeta {
    pub schema: u32,
    /// 远端 ETag；用于条件请求
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// 最近一次成功拉取（含 304）的时间；失败不写
    pub fetched_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
}

struct Header {
    schema: u32,
    updated: Option<String>,
}

fn is_date_shape(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
}

/// 解析文件顶部的 `<!-- pi-model-profiles schema=1 updated=YYYY-MM-DD -->` 注释头
fn parse_header(raw: &str) -> Result<Header, String> {
    let line = raw
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("<!--") && line.contains("pi-model-profiles"))
        .ok_or_else(|| "缺少 pi-model-profiles schema 注释头".to_string())?;
    let body = line.trim_start_matches("<!--").trim_end_matches("-->");
    let mut schema = None;
    let mut updated = None;
    for token in body.split_whitespace() {
        if let Some(value) = token.strip_prefix("schema=") {
            schema = Some(
                value
                    .parse::<u32>()
                    .map_err(|_| format!("schema 无法解析：{value}"))?,
            );
        } else if let Some(value) = token.strip_prefix("updated=") {
            if !is_date_shape(value) {
                return Err(format!("updated 不是 YYYY-MM-DD：{value}"));
            }
            updated = Some(value.to_string());
        }
    }
    let schema = schema.ok_or_else(|| "注释头缺少 schema".to_string())?;
    if schema > KNOWN_SCHEMA {
        return Err(format!(
            "目录 schema={schema} 高于客户端支持的 {KNOWN_SCHEMA}，请更新 K Switch"
        ));
    }
    Ok(Header { schema, updated })
}

fn parse_opt_i64(cell: &str, lineno: usize) -> Result<Option<i64>, String> {
    if cell == "-" {
        Ok(None)
    } else {
        let n: i64 = cell
            .parse()
            .map_err(|_| format!("第 {lineno} 行数字无法解析：{cell}"))?;
        if n <= 0 || n % 1024 != 0 {
            return Err(format!(
                "第 {lineno} 行 token 数值必须是 1024 的正倍数：{cell}"
            ));
        }
        Ok(Some(n))
    }
}

fn parse_thinking(cell: &str, lineno: usize) -> Result<Option<Vec<(String, String)>>, String> {
    if cell == "-" {
        return Ok(None);
    }
    let mut pairs: Vec<(String, String)> = Vec::new();
    for part in cell.split(',') {
        let (k, v) = part
            .trim()
            .split_once('=')
            .ok_or_else(|| format!("第 {lineno} 行 thinking 条目缺 =：{part}"))?;
        let k = k.trim();
        let v = v.trim();
        if !THINKING_LEVELS.contains(&k) || v.is_empty() {
            return Err(format!("第 {lineno} 行 thinking 条目不合法：{part}"));
        }
        pairs.push((k.to_string(), v.to_string()));
    }
    for level in THINKING_LEVELS {
        if pairs.iter().filter(|(k, _)| k == level).count() != 1 {
            return Err(format!("第 {lineno} 行 thinking 必须覆盖 {level} 且仅一次"));
        }
    }
    Ok(Some(pairs))
}

/// 解析并校验一份目录文本（种子与远端共用同一套规则）
pub fn parse_catalog(raw: &str, source: CatalogSource) -> Result<Catalog, String> {
    let header = parse_header(raw)?;
    let mut entries = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let line = line.trim();
        if !line.starts_with('|') {
            continue;
        }
        let lineno = idx + 1;
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() != 5 || cells[0] == "keyword" || cells[0].starts_with('-') {
            continue;
        }
        let keyword = cells[0].to_lowercase();
        if keyword.is_empty() {
            return Err(format!("第 {lineno} 行关键词为空"));
        }
        if cells[0] != keyword {
            return Err(format!("第 {lineno} 行关键词必须全小写：{}", cells[0]));
        }
        entries.push(ProfileEntry {
            keyword,
            context_window: parse_opt_i64(cells[1], lineno)?,
            max_tokens: parse_opt_i64(cells[2], lineno)?,
            thinking: parse_thinking(cells[3], lineno)?,
            text_only: match cells[4] {
                "-" => false,
                "text" => true,
                other => return Err(format!("第 {lineno} 行 input 列只接受 - 或 text：{other}")),
            },
        });
    }
    if entries.is_empty() {
        return Err("Pi 模型画像目录为空".to_string());
    }
    validate_default_row(&entries[0])?;
    validate_sorted(&entries[1..])?;
    Ok(Catalog {
        entries,
        markdown: raw.to_string(),
        source,
        schema: header.schema,
        updated: header.updated,
    })
}

fn validate_default_row(row: &ProfileEntry) -> Result<(), String> {
    if row.keyword != DEFAULT_ROW_KEYWORD {
        return Err(format!(
            "首行必须是「{DEFAULT_ROW_KEYWORD}」，实际为「{}」",
            row.keyword
        ));
    }
    if row.context_window != Some(FALLBACK_CONTEXT_WINDOW)
        || row.max_tokens != Some(FALLBACK_MAX_TOKENS)
        || row.thinking.is_some()
        || row.text_only
    {
        return Err(format!(
            "「{DEFAULT_ROW_KEYWORD}」行必须等于兜底值（{FALLBACK_CONTEXT_WINDOW} / {FALLBACK_MAX_TOKENS} / - / -）"
        ));
    }
    Ok(())
}

fn validate_sorted(rows: &[ProfileEntry]) -> Result<(), String> {
    for pair in rows.windows(2) {
        if pair[0].keyword > pair[1].keyword {
            return Err(format!(
                "除首行外必须按 keyword 升序：{} 排在 {} 之前",
                pair[0].keyword, pair[1].keyword
            ));
        }
    }
    Ok(())
}

/// 数据目录下的缓存文件路径
pub fn cache_path() -> PathBuf {
    data_dir::resolve_data_dir().path.join(CATALOG_FILE_NAME)
}

/// 数据目录下的元数据文件路径
pub fn meta_path() -> PathBuf {
    data_dir::resolve_data_dir()
        .path
        .join(CATALOG_META_FILE_NAME)
}

fn read_meta(path: &Path) -> Option<CatalogMeta> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

/// 解析生效状态：缓存可读且合法则用它，否则回落到种子并记录原因。
pub fn resolve(cache: &Path, meta: &Path) -> CatalogState {
    let last_fetched_at = read_meta(meta).map(|m| m.fetched_at);
    match std::fs::read_to_string(cache) {
        Ok(raw) => match parse_catalog(&raw, CatalogSource::Remote) {
            Ok(catalog) => CatalogState {
                catalog: Arc::new(catalog),
                error: None,
                last_fetched_at,
            },
            Err(error) => CatalogState {
                catalog: Arc::new(seed_catalog()),
                error: Some(format!("本机缓存不可用，已回退内置版本：{error}")),
                last_fetched_at,
            },
        },
        Err(_) => CatalogState {
            catalog: Arc::new(seed_catalog()),
            error: None,
            last_fetched_at,
        },
    }
}

fn seed_catalog() -> Catalog {
    parse_catalog(SEED_MARKDOWN, CatalogSource::Builtin).expect("内置 Pi 模型画像目录格式损坏")
}

static STATE: OnceLock<RwLock<CatalogState>> = OnceLock::new();

fn state() -> &'static RwLock<CatalogState> {
    STATE.get_or_init(|| RwLock::new(resolve(&cache_path(), &meta_path())))
}

/// 当前生效状态快照
pub fn current() -> CatalogState {
    state().read().expect("Pi 模型画像目录读锁被毒化").clone()
}

/// 整体替换生效状态（拉取成功或恢复内置后调用）
pub fn replace(next: CatalogState) {
    *state().write().expect("Pi 模型画像目录写锁被毒化") = next;
}

/// 匹配语义（ADR 0012）：大小写不敏感子串；多命中取输入串中位置最靠前者，同位取更长者。
pub fn find_profile(model_id: &str) -> Option<ProfileEntry> {
    find_profile_in(&current().catalog, model_id)
}

/// 在指定目录上做匹配（便于以目录为接缝测试，不触碰进程级生效状态）。
pub fn find_profile_in(catalog: &Catalog, model_id: &str) -> Option<ProfileEntry> {
    let id = model_id.to_lowercase();
    catalog
        .entries
        .iter()
        .filter_map(|entry| {
            id.find(entry.keyword.as_str())
                .map(|pos| (pos, std::cmp::Reverse(entry.keyword.len()), entry))
        })
        .min_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)))
        .map(|(_, _, entry)| entry.clone())
}

/// 面向界面的目录快照
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSnapshot {
    pub markdown: String,
    pub source: &'static str,
    pub entry_count: usize,
    pub last_fetched_at: Option<String>,
    pub error: Option<String>,
}

impl From<&CatalogState> for CatalogSnapshot {
    fn from(state: &CatalogState) -> Self {
        Self {
            markdown: state.catalog.markdown.clone(),
            source: state.catalog.source.as_str(),
            entry_count: state.catalog.entry_count(),
            last_fetched_at: state.last_fetched_at.clone(),
            error: state.error.clone(),
        }
    }
}

/// 最近一次成功拉取的时间（ISO-8601 UTC 秒精度）
fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// 是否仍在自动检查窗口内（`fetched_at` 距今 < 24h）
pub fn is_fresh(fetched_at: Option<&str>) -> bool {
    let Some(raw) = fetched_at else {
        return false;
    };
    let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(raw) else {
        return false;
    };
    let elapsed = chrono::Utc::now().signed_duration_since(parsed.with_timezone(&chrono::Utc));
    elapsed >= chrono::Duration::zero()
        && elapsed < chrono::Duration::hours(AUTO_CHECK_WINDOW_HOURS)
}

fn persist_meta(path: &Path, meta: &CatalogMeta) -> Result<(), String> {
    let json = serde_json::to_string_pretty(meta).map_err(|e| e.to_string())?;
    atomic_write(path, json.as_bytes()).map_err(|e| e.to_string())
}

fn persist_cache(path: &Path, markdown: &str) -> Result<(), String> {
    atomic_write(path, markdown.as_bytes()).map_err(|e| e.to_string())
}

/// 记录一次失败：保留现有生效目录，只把原因挂到状态上
fn note_error(message: String) {
    let mut next = current();
    next.error = Some(message);
    replace(next);
}

async fn fetch_text(url: &'static str, etag: Option<String>) -> Result<FetchAttempt, String> {
    let client = crate::proxy::http_client::get();
    let mut request = client.get(url).timeout(REQUEST_TIMEOUT);
    if let Some(etag) = etag {
        request = request.header(reqwest::header::IF_NONE_MATCH, etag);
    }
    let response = request.send().await.map_err(|e| e.to_string())?;
    if response.status() == reqwest::StatusCode::NOT_MODIFIED {
        return Ok(FetchAttempt::NotModified);
    }
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }
    let etag = response
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let text = response.text().await.map_err(|e| e.to_string())?;
    Ok(FetchAttempt::Fetched { text, etag })
}

pub enum FetchAttempt {
    NotModified,
    Fetched { text: String, etag: Option<String> },
}

/// 按 spec 拉取远端目录并切换生效目录。
///
/// `force = false` 时若仍在 24h 窗口内直接返回当前快照（自动路径）；
/// `force = true` 忽略窗口（手动刷新）。任何失败都保留现有生效目录。
/// 一次拉取尝试的结果
pub enum FetchOutcome {
    NotModified,
    Fetched { text: String, etag: Option<String> },
    Failed(String),
}

/// 对一次尝试的处置结论（纯计算，不落盘、不改内存状态）
pub enum Applied {
    NotModified {
        meta: CatalogMeta,
    },
    Updated {
        catalog: Catalog,
        markdown: String,
        meta: CatalogMeta,
    },
}

/// 判定一次拉取尝试是否可采用；不可采用时返回原因，调用方保留现有生效目录。
pub fn apply_attempt(
    outcome: FetchOutcome,
    url: &str,
    previous: Option<&CatalogMeta>,
    now: &str,
) -> Result<Applied, String> {
    match outcome {
        FetchOutcome::Failed(error) => Err(error),
        FetchOutcome::NotModified => Ok(Applied::NotModified {
            meta: CatalogMeta {
                schema: previous.map(|m| m.schema).unwrap_or(KNOWN_SCHEMA),
                etag: previous.and_then(|m| m.etag.clone()),
                fetched_at: now.to_string(),
                source_url: Some(url.to_string()),
            },
        }),
        FetchOutcome::Fetched { text, etag } => {
            let catalog = parse_catalog(&text, CatalogSource::Remote)
                .map_err(|error| format!("远端内容不可用：{error}"))?;
            Ok(Applied::Updated {
                meta: CatalogMeta {
                    schema: catalog.schema,
                    etag,
                    fetched_at: now.to_string(),
                    source_url: Some(url.to_string()),
                },
                catalog,
                markdown: text,
            })
        }
    }
}

/// 目录文件对（缓存正文与元数据）
pub struct CatalogPaths<'a> {
    pub cache: &'a Path,
    pub meta: &'a Path,
}

pub async fn refresh(force: bool) -> CatalogSnapshot {
    refresh_with(
        force,
        CatalogPaths {
            cache: &cache_path(),
            meta: &meta_path(),
        },
        fetch_text,
    )
    .await
}

/// 拉取主体：`fetch` 是注入点（生产用 `fetch_text`，测试用假实现）。
pub async fn refresh_with<F, Fut>(force: bool, paths: CatalogPaths<'_>, fetch: F) -> CatalogSnapshot
where
    F: Fn(&'static str, Option<String>) -> Fut,
    Fut: std::future::Future<Output = Result<FetchAttempt, String>>,
{
    let current_state = current();
    let meta = read_meta(paths.meta);

    if !force && is_fresh(current_state.last_fetched_at.as_deref()) {
        return CatalogSnapshot::from(&current_state);
    }

    let etag = meta.as_ref().and_then(|m| m.etag.clone());
    let mut errors: Vec<String> = Vec::new();

    for (index, url) in [PRIMARY_URL, FALLBACK_URL].into_iter().enumerate() {
        let attempt_etag = if index == 0 { etag.clone() } else { None };
        let outcome = match fetch(url, attempt_etag).await {
            Ok(FetchAttempt::NotModified) => FetchOutcome::NotModified,
            Ok(FetchAttempt::Fetched { text, etag }) => FetchOutcome::Fetched { text, etag },
            Err(error) => FetchOutcome::Failed(format!("{url}：{error}")),
        };

        match apply_attempt(outcome, url, meta.as_ref(), &now_iso()) {
            Ok(Applied::NotModified { meta: updated }) => {
                if let Err(error) = persist_meta(paths.meta, &updated) {
                    errors.push(format!("写入元数据失败：{error}"));
                    continue;
                }
                let mut next = current();
                next.error = None;
                next.last_fetched_at = Some(updated.fetched_at);
                replace(next);
                return CatalogSnapshot::from(&current());
            }
            Ok(Applied::Updated {
                catalog,
                markdown,
                meta: updated,
            }) => {
                if let Err(error) = persist_cache(paths.cache, &markdown) {
                    errors.push(format!("写入缓存失败：{error}"));
                    continue;
                }
                if let Err(error) = persist_meta(paths.meta, &updated) {
                    errors.push(format!("写入元数据失败：{error}"));
                    continue;
                }
                replace(CatalogState {
                    catalog: Arc::new(catalog),
                    error: None,
                    last_fetched_at: Some(updated.fetched_at),
                });
                return CatalogSnapshot::from(&current());
            }
            Err(error) => errors.push(error),
        }
    }

    let message = if errors.is_empty() {
        "检查更新失败".to_string()
    } else {
        format!("检查更新失败，沿用本地版本（{}）", errors.join("；"))
    };
    log::warn!("{message}");
    note_error(message);
    CatalogSnapshot::from(&current())
}

/// 删除本机缓存并切回内置种子（「恢复内置版本」）
pub fn restore_builtin() -> CatalogSnapshot {
    for path in [cache_path(), meta_path()] {
        if let Err(error) = std::fs::remove_file(&path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                log::warn!("删除 {} 失败：{error}", path.display());
            }
        }
    }
    replace(CatalogState {
        catalog: Arc::new(seed_catalog()),
        error: None,
        last_fetched_at: None,
    });
    CatalogSnapshot::from(&current())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CACHE_WITH_ONE_ENTRY: &str = "<!-- pi-model-profiles schema=1 updated=2026-12-01 -->\n\n\
| keyword | contextWindow | maxTokens | thinking | input |\n\
| --- | --- | --- | --- | --- |\n\
| 通用设置 | 1048576 | 131072 | - | - |\n\
| remote-only-model | - | - | - | - |\n";

    fn write(dir: &Path, name: &str, content: &str) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, content).unwrap();
        path
    }

    fn tempdir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "k-switch-catalog-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn meta(etag: &str, fetched_at: &str) -> CatalogMeta {
        CatalogMeta {
            schema: KNOWN_SCHEMA,
            etag: Some(etag.to_string()),
            fetched_at: fetched_at.to_string(),
            source_url: Some(PRIMARY_URL.to_string()),
        }
    }

    #[test]
    fn fresh_window_follows_fetched_at() {
        let now = chrono::Utc::now();
        let fresh =
            (now - chrono::Duration::hours(1)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let stale =
            (now - chrono::Duration::hours(25)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        assert!(is_fresh(Some(&fresh)), "1 小时前应在窗口内");
        assert!(!is_fresh(Some(&stale)), "25 小时前应超出窗口");
        assert!(!is_fresh(None), "无记录视为不新鲜");
        assert!(!is_fresh(Some("not-a-date")), "无法解析视为不新鲜");
    }

    #[test]
    fn not_modified_keeps_etag_and_bumps_time() {
        let previous = meta("\"abc\"", "2026-11-01T00:00:00Z");
        let applied = apply_attempt(
            FetchOutcome::NotModified,
            PRIMARY_URL,
            Some(&previous),
            "2026-12-01T00:00:00Z",
        )
        .expect("304 可接受");
        let Applied::NotModified { meta: updated } = applied else {
            panic!("304 应只更新元数据");
        };
        assert_eq!(updated.etag.as_deref(), Some("\"abc\""));
        assert_eq!(updated.fetched_at, "2026-12-01T00:00:00Z");
        assert_eq!(updated.source_url.as_deref(), Some(PRIMARY_URL));
    }

    #[test]
    fn invalid_remote_content_is_not_applied() {
        for (label, text) in [
            (
                "缺少 schema 头",
                "| keyword | contextWindow | maxTokens | thinking | input |
| --- | --- | --- | --- | --- |
| 通用设置 | 1048576 | 131072 | - | - |
",
            ),
            (
                "schema 超前",
                &CACHE_WITH_ONE_ENTRY.replace("schema=1", "schema=9"),
            ),
            (
                "token 非 1024 倍数",
                &CACHE_WITH_ONE_ENTRY
                    .replace("| remote-only-model | - |", "| remote-only-model | 3000 |"),
            ),
        ] {
            let outcome = FetchOutcome::Fetched {
                text: text.to_string(),
                etag: Some("\"new\"".to_string()),
            };
            let error = apply_attempt(outcome, PRIMARY_URL, None, "2026-12-01T00:00:00Z")
                .err()
                .unwrap_or_else(|| panic!("{label} 应被拒绝"));
            assert!(error.contains("远端内容不可用"), "{label}: {error}");
        }
    }

    #[test]
    fn valid_remote_content_replaces_catalog_and_records_etag() {
        let applied = apply_attempt(
            FetchOutcome::Fetched {
                text: CACHE_WITH_ONE_ENTRY.to_string(),
                etag: Some("\"new\"".to_string()),
            },
            FALLBACK_URL,
            None,
            "2026-12-01T00:00:00Z",
        )
        .expect("合法内容可采用");
        let Applied::Updated {
            catalog,
            markdown,
            meta: updated,
        } = applied
        else {
            panic!("应判定为已更新");
        };
        assert_eq!(catalog.source, CatalogSource::Remote);
        assert_eq!(catalog.entry_count(), 2);
        assert_eq!(markdown, CACHE_WITH_ONE_ENTRY);
        assert_eq!(updated.etag.as_deref(), Some("\"new\""));
        assert_eq!(updated.schema, KNOWN_SCHEMA);
        assert_eq!(updated.source_url.as_deref(), Some(FALLBACK_URL));
    }

    #[test]
    fn network_failure_is_reported_as_error() {
        let error = apply_attempt(
            FetchOutcome::Failed("connection refused".to_string()),
            PRIMARY_URL,
            None,
            "2026-12-01T00:00:00Z",
        )
        .err()
        .expect("网络失败应报错");
        assert!(error.contains("connection refused"), "{error}");
    }

    fn fake_fetcher(
        script: Vec<(&'static str, Result<(String, Option<String>), String>)>,
    ) -> impl Fn(
        &'static str,
        Option<String>,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<FetchAttempt, String>> + Send>,
    > {
        move |url: &'static str, _etag: Option<String>| {
            let found = script
                .iter()
                .find(|(probe, _)| *probe == url)
                .map(|(_, result)| result.clone());
            Box::pin(async move {
                match found {
                    Some(Ok((text, etag))) => Ok(FetchAttempt::Fetched { text, etag }),
                    Some(Err(error)) => Err(error),
                    None => Err(format!("{url}：no script")),
                }
            })
        }
    }

    #[test]
    #[serial_test::serial]
    fn refresh_falls_back_to_mirror_and_takes_effect_immediately() {
        let dir = tempdir("refresh-fallback");
        let paths = CatalogPaths {
            cache: &dir.join(CATALOG_FILE_NAME),
            meta: &dir.join(CATALOG_META_FILE_NAME),
        };
        let script: Vec<(&'static str, Result<(String, Option<String>), String>)> = vec![
            (PRIMARY_URL, Err("connection refused".to_string())),
            (
                FALLBACK_URL,
                Ok((
                    CACHE_WITH_ONE_ENTRY.to_string(),
                    Some("\"mirror\"".to_string()),
                )),
            ),
        ];
        let snapshot = futures::executor::block_on(refresh_with(true, paths, fake_fetcher(script)));

        assert_eq!(snapshot.source, "remote", "回退通道成功即应采用");
        assert_eq!(snapshot.entry_count, 2);
        assert!(snapshot.last_fetched_at.is_some());
        assert!(snapshot.error.is_none(), "{:?}", snapshot.error);
        assert!(dir.join(CATALOG_FILE_NAME).exists(), "正文应落盘");
        let meta = read_meta(&dir.join(CATALOG_META_FILE_NAME)).expect("meta 应落盘");
        assert_eq!(meta.etag.as_deref(), Some("\"mirror\""));
        assert_eq!(meta.source_url.as_deref(), Some(FALLBACK_URL));
        // 无需重启即影响预填
        assert!(crate::pi_models::pi_model_profile_defaults("remote-only-model").is_some());

        replace(CatalogState {
            catalog: Arc::new(seed_catalog()),
            error: None,
            last_fetched_at: None,
        });
    }

    #[test]
    #[serial_test::serial]
    fn refresh_keeps_effective_catalog_when_every_source_fails() {
        let dir = tempdir("refresh-all-fail");
        let paths = CatalogPaths {
            cache: &dir.join(CATALOG_FILE_NAME),
            meta: &dir.join(CATALOG_META_FILE_NAME),
        };
        let script: Vec<(&'static str, Result<(String, Option<String>), String>)> = vec![
            (PRIMARY_URL, Err("timeout".to_string())),
            (FALLBACK_URL, Err("timeout".to_string())),
        ];
        let snapshot = futures::executor::block_on(refresh_with(true, paths, fake_fetcher(script)));

        assert_eq!(snapshot.source, "builtin", "无缓存时沿用内置");
        assert_eq!(snapshot.entry_count, 30);
        let error = snapshot.error.expect("应记录失败原因");
        assert!(error.contains("沿用本地版本"), "{error}");
        assert!(!dir.join(CATALOG_FILE_NAME).exists(), "失败不落盘");

        replace(CatalogState {
            catalog: Arc::new(seed_catalog()),
            error: None,
            last_fetched_at: None,
        });
    }

    #[test]
    #[serial_test::serial]
    fn refresh_skips_request_inside_the_window_unless_forced() {
        let dir = tempdir("refresh-window");
        let paths = CatalogPaths {
            cache: &dir.join(CATALOG_FILE_NAME),
            meta: &dir.join(CATALOG_META_FILE_NAME),
        };
        let fresh = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        replace(CatalogState {
            catalog: Arc::new(seed_catalog()),
            error: None,
            last_fetched_at: Some(fresh),
        });

        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let calls_probe = calls.clone();
        let counting = move |_url: &'static str, _etag: Option<String>| {
            calls_probe.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Box::pin(async { Err::<FetchAttempt, String>("should not be called".to_string()) })
                as std::pin::Pin<
                    Box<dyn std::future::Future<Output = Result<FetchAttempt, String>> + Send>,
                >
        };
        let paths_auto = CatalogPaths {
            cache: paths.cache,
            meta: paths.meta,
        };
        futures::executor::block_on(refresh_with(false, paths_auto, counting));
        assert_eq!(
            calls.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "窗口内自动路径不应发请求"
        );

        let forced_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let forced_probe = forced_calls.clone();
        let counting_forced = move |_url: &'static str, _etag: Option<String>| {
            forced_probe.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Box::pin(async { Err::<FetchAttempt, String>("offline".to_string()) })
                as std::pin::Pin<
                    Box<dyn std::future::Future<Output = Result<FetchAttempt, String>> + Send>,
                >
        };
        let paths_manual = CatalogPaths {
            cache: paths.cache,
            meta: paths.meta,
        };
        futures::executor::block_on(refresh_with(true, paths_manual, counting_forced));
        assert!(
            forced_calls.load(std::sync::atomic::Ordering::SeqCst) > 0,
            "手动路径必须真的发请求"
        );

        replace(CatalogState {
            catalog: Arc::new(seed_catalog()),
            error: None,
            last_fetched_at: None,
        });
    }

    #[test]
    #[serial_test::serial]
    fn replacing_the_effective_catalog_changes_defaults_without_restart() {
        // 同一进程内前后对比：热替换后 pi_new_model_defaults 立刻跟随（193/194 的验收点）
        let before = crate::pi_models::pi_new_model_defaults("remote-only-model");
        assert_eq!(before["contextWindow"], serde_json::json!(1_048_576));
        assert_eq!(before["maxTokens"], serde_json::json!(131_072));

        let remote = parse_catalog(CACHE_WITH_ONE_ENTRY, CatalogSource::Remote).unwrap();
        replace(CatalogState {
            catalog: Arc::new(remote),
            error: None,
            last_fetched_at: Some("2026-12-01T00:00:00Z".to_string()),
        });
        let after = crate::pi_models::pi_new_model_defaults("remote-only-model");
        assert_eq!(after["maxTokens"], serde_json::json!(131_072));
        assert!(pi_model_defaults_exists("remote-only-model"));

        // 还原：避免污染其他用例
        replace(CatalogState {
            catalog: Arc::new(seed_catalog()),
            error: None,
            last_fetched_at: None,
        });
    }

    fn pi_model_defaults_exists(model_id: &str) -> bool {
        crate::pi_models::pi_model_profile_defaults(model_id).is_some()
    }

    #[test]
    fn find_profile_reads_whichever_catalog_is_effective() {
        // 目录为接缝：同一模型 ID 在不同目录下得到不同结果，无需触碰进程级状态
        let seed = seed_catalog();
        assert!(find_profile_in(&seed, "gpt-6.2-sol").is_some());
        assert!(find_profile_in(&seed, "remote-only-model").is_none());

        let remote = parse_catalog(CACHE_WITH_ONE_ENTRY, CatalogSource::Remote).unwrap();
        assert!(find_profile_in(&remote, "remote-only-model").is_some());
        assert!(find_profile_in(&remote, "gpt-6.2-sol").is_none());
    }

    #[test]
    fn seed_has_schema_header_and_valid_rows() {
        let catalog = parse_catalog(SEED_MARKDOWN, CatalogSource::Builtin).unwrap();
        assert_eq!(catalog.schema, KNOWN_SCHEMA);
        assert_eq!(catalog.entries.len(), 30, "种子应恰含 30 条（含通用设置）");
        assert_eq!(catalog.entries[0].keyword, DEFAULT_ROW_KEYWORD);
        assert_eq!(catalog.entries[0].context_window, Some(1_048_576));
        assert_eq!(catalog.entries[0].max_tokens, Some(131_072));
        assert!(catalog.entries[0].thinking.is_none());
        assert!(!catalog.entries[0].text_only);
    }

    #[test]
    fn schema_header_is_required() {
        let raw = CACHE_WITH_ONE_ENTRY.replace(
            "<!-- pi-model-profiles schema=1 updated=2026-12-01 -->\n",
            "",
        );
        let err = parse_catalog(&raw, CatalogSource::Remote).unwrap_err();
        assert!(err.contains("schema"), "{err}");
    }

    #[test]
    fn future_schema_is_rejected() {
        let raw = CACHE_WITH_ONE_ENTRY.replace("schema=1", "schema=2");
        let err = parse_catalog(&raw, CatalogSource::Remote).unwrap_err();
        assert!(err.contains("高于客户端支持"), "{err}");
    }

    #[test]
    fn malformed_rows_are_rejected() {
        // token 非 1024 倍数
        let raw = CACHE_WITH_ONE_ENTRY
            .replace("| remote-only-model | - |", "| remote-only-model | 1000 |");
        assert!(parse_catalog(&raw, CatalogSource::Remote).is_err());
        // thinking 缺档
        let raw = CACHE_WITH_ONE_ENTRY.replace(
            "| remote-only-model | - | - | - | - |",
            "| remote-only-model | - | - | low=low | - |",
        );
        assert!(parse_catalog(&raw, CatalogSource::Remote).is_err());
        // keyword 非升序
        let raw =
            format!("{CACHE_WITH_ONE_ENTRY}| zzz | - | - | - | - |\n| aaa | - | - | - | - |\n");
        assert!(parse_catalog(&raw, CatalogSource::Remote).is_err());
        // input 非法
        let raw = CACHE_WITH_ONE_ENTRY.replace(
            "| remote-only-model | - | - | - | - |",
            "| remote-only-model | - | - | - | image |",
        );
        assert!(parse_catalog(&raw, CatalogSource::Remote).is_err());
        // 首行不是通用设置
        let raw = format!(
            "<!-- pi-model-profiles schema=1 updated=2026-12-01 -->\n\n\
| keyword | contextWindow | maxTokens | thinking | input |\n\
| --- | --- | --- | --- | --- |\n\
| other | 1048576 | 131072 | - | - |\n"
        );
        assert!(parse_catalog(&raw, CatalogSource::Remote).is_err());
    }

    #[test]
    fn cache_wins_over_seed() {
        let dir = tempdir("cache-wins");
        let cache = write(&dir, CATALOG_FILE_NAME, CACHE_WITH_ONE_ENTRY);
        let meta = write(
            &dir,
            CATALOG_META_FILE_NAME,
            r#"{"schema":1,"etag":"\"abc\"","fetchedAt":"2026-12-01T09:12:33Z","sourceUrl":"https://example.test/catalog.md"}"#,
        );
        let state = resolve(&cache, &meta);
        assert_eq!(state.catalog.source, CatalogSource::Remote);
        assert_eq!(state.catalog.entry_count(), 2);
        assert_eq!(
            state.last_fetched_at.as_deref(),
            Some("2026-12-01T09:12:33Z")
        );
        assert!(state.error.is_none());
    }

    #[test]
    fn missing_cache_falls_back_to_seed() {
        let dir = tempdir("missing");
        let state = resolve(
            &dir.join(CATALOG_FILE_NAME),
            &dir.join(CATALOG_META_FILE_NAME),
        );
        assert_eq!(state.catalog.source, CatalogSource::Builtin);
        assert_eq!(state.catalog.entry_count(), 30);
        assert!(state.error.is_none());
        assert!(state.last_fetched_at.is_none());
    }

    #[test]
    fn broken_cache_falls_back_to_seed_with_reason() {
        let dir = tempdir("broken");
        let cache = write(&dir, CATALOG_FILE_NAME, "| keyword |\n| --- |\n");
        let state = resolve(&cache, &dir.join(CATALOG_META_FILE_NAME));
        assert_eq!(state.catalog.source, CatalogSource::Builtin);
        assert_eq!(state.catalog.entry_count(), 30);
        let error = state.error.expect("应带错误原因");
        assert!(error.contains("回退内置版本"), "{error}");
    }
}
