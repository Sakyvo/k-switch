use crate::database::{lock_conn, Database};
use crate::error::AppError;
use rusqlite::{
    params, params_from_iter,
    types::{Value as SqlValue, ValueRef},
    Connection, OpenFlags, OptionalExtension, Transaction,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
#[cfg(feature = "test-hooks")]
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

const DECISION_KEY: &str = "official_migration_decision_v1";
const DECISION_MIGRATED: &str = "migrated";
const DECISION_FRESH_START: &str = "fresh_start";
const MAX_OFFICIAL_SCHEMA_VERSION: i32 = 11;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MigrationGateStatus {
    DiscoveryRequired,
    NotRequired,
    DecisionRequired,
    SourceSelectionRequired,
    Completed,
    FreshStart,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum OfficialSourceFormat {
    Sqlite,
    LegacyJson,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum OfficialSourceSupport {
    #[default]
    Supported,
    UnsupportedFuture,
    UnsupportedVersion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialSource {
    pub id: String,
    pub format: OfficialSourceFormat,
    pub display_path: String,
    pub schema_version: Option<i32>,
    pub has_user_data: bool,
    #[serde(default)]
    pub support_state: OfficialSourceSupport,
    #[serde(skip)]
    path: PathBuf,
    #[serde(skip)]
    fingerprint: SourceFingerprint,
    #[serde(skip)]
    external_fingerprints: Vec<ExternalFingerprint>,
}

#[derive(Debug, Clone, Default)]
struct SourceFingerprint {
    digest: String,
}

#[derive(Debug, Clone)]
struct ExternalFingerprint {
    path: PathBuf,
    fingerprint: SourceFingerprint,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationGate {
    pub status: MigrationGateStatus,
    pub sources: Vec<OfficialSource>,
}

impl MigrationGate {
    pub fn allows_destination_initialization(&self) -> bool {
        !matches!(
            self.status,
            MigrationGateStatus::DiscoveryRequired
                | MigrationGateStatus::DecisionRequired
                | MigrationGateStatus::SourceSelectionRequired
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    pub providers_imported: usize,
    pub universal_providers_imported: usize,
    pub current_selection_mismatch: bool,
    #[serde(default)]
    pub needs_credential_count: usize,
    #[serde(default)]
    pub oauth_accounts_imported: usize,
    #[serde(default)]
    pub oauth_relogin_required: bool,
    #[serde(default)]
    pub omitted_field_paths: Vec<String>,
    /// 未在任何应用中启用的 MCP server 数量与名称（只含名称，不含配置值）。
    #[serde(default)]
    pub skipped_mcp_count: usize,
    #[serde(default)]
    pub skipped_mcp_names: Vec<String>,
    /// 未在任何应用中引用的 Skill 数量与名称。
    #[serde(default)]
    pub skipped_skill_count: usize,
    #[serde(default)]
    pub skipped_skill_names: Vec<String>,
}

#[derive(Debug)]
struct SourceProvider {
    id: String,
    app_type: String,
    name: String,
    settings_config: String,
    website_url: Option<String>,
    category: Option<String>,
    created_at: Option<i64>,
    sort_index: Option<i64>,
    notes: Option<String>,
    meta: String,
    common_config_profile_id: Option<String>,
    is_current: bool,
    in_failover_queue: bool,
}

#[derive(Debug)]
struct SourceEndpoint {
    provider_id: String,
    app_type: String,
    url: String,
    added_at: Option<i64>,
}

#[derive(Debug)]
struct SourceSnapshot {
    providers: Vec<SourceProvider>,
    endpoints: Vec<SourceEndpoint>,
    universal_providers: Option<String>,
    universal_provider_count: usize,
    tables: SourceTables,
    legacy_common_configs: HashMap<String, String>,
    final_files: Vec<FinalFileArtifact>,
    metadata: SnapshotMigrationMetadata,
}

#[derive(Debug, Default)]
struct SnapshotMigrationMetadata {
    needs_credential_count: usize,
    oauth_accounts_imported: usize,
    oauth_relogin_required: bool,
    omitted_field_paths: Vec<String>,
    skipped_mcp_names: Vec<String>,
    skipped_skill_names: Vec<String>,
    skipped_skill_directories: Vec<String>,
}

#[derive(Debug)]
struct FinalFileArtifact {
    relative_path: PathBuf,
    bytes: Vec<u8>,
}

#[derive(Debug)]
struct WrittenFileRollback {
    path: PathBuf,
    previous: Option<Vec<u8>>,
}

#[derive(Debug, Default)]
struct SourceTables {
    mcp_servers: Vec<SourceTableRow>,
    skills: Vec<SourceTableRow>,
    skill_repos: Vec<SourceTableRow>,
    settings: Vec<(String, String)>,
    proxy_config: Vec<SourceTableRow>,
    model_pricing: Vec<SourceTableRow>,
    common_config_profiles: Vec<SourceTableRow>,
}

#[derive(Debug)]
struct SourceTableRow {
    columns: Vec<String>,
    values: Vec<SqlValue>,
}

pub struct OfficialMigrationService;

#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficialMigrationFault {
    AfterFirstProvider,
    AfterFirstFinalFile,
}

#[cfg(feature = "test-hooks")]
thread_local! {
    static MIGRATION_FAULT: Cell<Option<OfficialMigrationFault>> = const { Cell::new(None) };
}

#[cfg(feature = "test-hooks")]
pub fn configure_official_migration_fault_for_test(fault: Option<OfficialMigrationFault>) {
    MIGRATION_FAULT.with(|cell| cell.set(fault));
}

#[cfg(feature = "test-hooks")]
fn inject_after_first_provider_for_test(index: usize) -> Result<(), AppError> {
    let should_fail = index == 0
        && MIGRATION_FAULT.with(|cell| {
            if cell.get() == Some(OfficialMigrationFault::AfterFirstProvider) {
                cell.set(None);
                true
            } else {
                false
            }
        });
    if should_fail {
        return Err(AppError::Database(
            "injected migration failure after first provider".to_string(),
        ));
    }
    Ok(())
}

#[cfg(not(feature = "test-hooks"))]
fn inject_after_first_provider_for_test(_index: usize) -> Result<(), AppError> {
    Ok(())
}

#[cfg(feature = "test-hooks")]
fn inject_after_final_file_for_test(index: usize) -> Result<(), AppError> {
    let should_fail = index == 0
        && MIGRATION_FAULT.with(|cell| {
            if cell.get() == Some(OfficialMigrationFault::AfterFirstFinalFile) {
                cell.set(None);
                true
            } else {
                false
            }
        });
    if should_fail {
        return Err(AppError::Database(
            "injected migration failure after first final file".to_string(),
        ));
    }
    Ok(())
}

#[cfg(not(feature = "test-hooks"))]
fn inject_after_final_file_for_test(_index: usize) -> Result<(), AppError> {
    Ok(())
}

impl OfficialMigrationService {
    pub fn preflight(database: &Database) -> Result<MigrationGate, AppError> {
        let status = match database.get_setting(DECISION_KEY)?.as_deref() {
            Some(DECISION_MIGRATED) => MigrationGateStatus::Completed,
            Some(DECISION_FRESH_START) => MigrationGateStatus::FreshStart,
            Some(_) => {
                return Err(AppError::Database(
                    "Unknown official migration decision".to_string(),
                ));
            }
            None if !database.is_empty_for_official_migration()? => {
                MigrationGateStatus::NotRequired
            }
            None => MigrationGateStatus::DiscoveryRequired,
        };

        Ok(MigrationGate {
            status,
            sources: Vec::new(),
        })
    }

    pub fn discover_official_sources() -> Result<Vec<OfficialSource>, AppError> {
        let mut directories = vec![crate::config::get_home_dir().join(".cc-switch")];
        let isolated_test_home = std::env::var_os("CC_SWITCH_TEST_HOME").is_some();

        if !isolated_test_home {
            if let Some(home) = std::env::var_os("HOME") {
                directories.push(PathBuf::from(home).join(".cc-switch"));
            }
            if let Some(override_dir) = read_official_store_override() {
                directories.push(override_dir);
            }
        }
        if let Some(extra) = std::env::var_os("CC_SWITCH_OFFICIAL_SOURCE_DIRS") {
            directories.extend(std::env::split_paths(&extra));
        }

        let mut seen = HashSet::new();
        let mut sources = Vec::new();
        for directory in directories {
            let directory = directory.canonicalize().unwrap_or(directory);
            if !seen.insert(directory.clone()) {
                continue;
            }

            let database_path = directory.join("cc-switch.db");
            if database_path.is_file() {
                sources.push(Self::inspect_sqlite_source(&database_path)?);
            }

            let json_path = directory.join("config.json");
            if json_path.is_file() {
                sources.push(Self::inspect_legacy_json_source(&json_path)?);
            }
        }
        sources.sort_by(|left, right| left.display_path.cmp(&right.display_path));
        Ok(sources)
    }

    pub fn inspect_sqlite_source(path: &Path) -> Result<OfficialSource, AppError> {
        let path = path
            .canonicalize()
            .map_err(|error| AppError::io(path, error))?;
        let fingerprint = fingerprint_sqlite_source(&path)?;
        let external_fingerprints = fingerprint_external_candidates(&path)?;
        let conn = open_read_only(&path)?;
        let schema_version: i32 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(|error| safe_source_error("schema version", error))?;
        let support_state = if schema_version > MAX_OFFICIAL_SCHEMA_VERSION {
            OfficialSourceSupport::UnsupportedFuture
        } else if schema_version < 1 {
            OfficialSourceSupport::UnsupportedVersion
        } else {
            OfficialSourceSupport::Supported
        };
        let has_user_data = if support_state == OfficialSourceSupport::Supported {
            source_has_user_data(&conn, &path)?
        } else {
            // Unknown schemas are deliberately not inspected. The existence of a
            // source is enough to require an explicit user decision.
            true
        };
        let mut hasher = Sha256::new();
        hasher.update(path.to_string_lossy().as_bytes());
        let id = format!("sqlite-{:x}", hasher.finalize());

        Ok(OfficialSource {
            id,
            format: OfficialSourceFormat::Sqlite,
            display_path: path.display().to_string(),
            schema_version: Some(schema_version),
            has_user_data,
            support_state,
            path,
            fingerprint,
            external_fingerprints,
        })
    }

    pub fn inspect_legacy_json_source(path: &Path) -> Result<OfficialSource, AppError> {
        let path = path
            .canonicalize()
            .map_err(|error| AppError::io(path, error))?;
        let bytes = std::fs::read(&path).map_err(|error| AppError::io(&path, error))?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|_| AppError::Config("Invalid JSON in official config.json".to_string()))?;
        let fingerprint = fingerprint_path(&path)?;
        let external_fingerprints = fingerprint_external_candidates(&path)?;
        let mut hasher = Sha256::new();
        hasher.update(path.to_string_lossy().as_bytes());
        let id = format!("json-{:x}", hasher.finalize());

        Ok(OfficialSource {
            id,
            format: OfficialSourceFormat::LegacyJson,
            display_path: path.display().to_string(),
            schema_version: None,
            has_user_data: legacy_json_has_user_data(&value),
            support_state: OfficialSourceSupport::Supported,
            path,
            fingerprint,
            external_fingerprints,
        })
    }

    pub fn probe(
        database: &Database,
        sources: Vec<OfficialSource>,
    ) -> Result<MigrationGate, AppError> {
        let preflight = Self::preflight(database)?;
        if preflight.status != MigrationGateStatus::DiscoveryRequired {
            return Ok(preflight);
        }

        let sources = sources
            .into_iter()
            .filter(|source| source.has_user_data)
            .collect::<Vec<_>>();
        let status = match sources.len() {
            0 => MigrationGateStatus::NotRequired,
            1 => MigrationGateStatus::DecisionRequired,
            _ => MigrationGateStatus::SourceSelectionRequired,
        };

        Ok(MigrationGate { status, sources })
    }

    pub fn migrate(
        database: &Database,
        source: &OfficialSource,
    ) -> Result<MigrationReport, AppError> {
        if !source.has_user_data {
            return Err(AppError::InvalidInput(
                "The selected official source contains no migratable data".to_string(),
            ));
        }
        if database.get_setting(DECISION_KEY)?.is_some()
            || !database.is_empty_for_official_migration()?
        {
            return Err(AppError::InvalidInput(
                "The Lite instance is no longer empty".to_string(),
            ));
        }

        if source.support_state != OfficialSourceSupport::Supported {
            let version = source
                .schema_version
                .map(|value| format!("v{value}"))
                .unwrap_or_else(|| "unknown".to_string());
            return Err(AppError::InvalidInput(format!(
                "Official source {} uses unsupported schema {version}; supported SQLite schemas are v1-v{MAX_OFFICIAL_SCHEMA_VERSION}",
                source.display_path
            )));
        }

        verify_source_fingerprints(source)?;
        let mut snapshot = match source.format {
            OfficialSourceFormat::Sqlite => read_sqlite_snapshot(source)?,
            OfficialSourceFormat::LegacyJson => read_legacy_json_snapshot(source)?,
        };
        prepare_snapshot_for_import(&mut snapshot)?;
        verify_source_fingerprints(source)?;

        let providers_imported = snapshot.providers.len();
        let universal_providers_imported = snapshot.universal_provider_count;
        let current_selection_mismatch = has_current_selection_mismatch(&snapshot);
        let needs_credential_count = snapshot.metadata.needs_credential_count;
        let oauth_accounts_imported = snapshot.metadata.oauth_accounts_imported;
        let oauth_relogin_required = snapshot.metadata.oauth_relogin_required;
        let omitted_field_paths = snapshot.metadata.omitted_field_paths.clone();
        let skipped_mcp_names = snapshot.metadata.skipped_mcp_names.clone();
        let skipped_skill_names = snapshot.metadata.skipped_skill_names.clone();
        import_snapshot(database, snapshot, source)?;

        Ok(MigrationReport {
            providers_imported,
            universal_providers_imported,
            current_selection_mismatch,
            needs_credential_count,
            oauth_accounts_imported,
            oauth_relogin_required,
            omitted_field_paths,
            skipped_mcp_count: skipped_mcp_names.len(),
            skipped_mcp_names,
            skipped_skill_count: skipped_skill_names.len(),
            skipped_skill_names,
        })
    }

    pub fn choose_fresh_start(database: &Database) -> Result<(), AppError> {
        if database.get_setting(DECISION_KEY)?.is_some()
            || !database.is_empty_for_official_migration()?
        {
            return Err(AppError::InvalidInput(
                "The Lite instance is no longer empty".to_string(),
            ));
        }
        database.set_setting(DECISION_KEY, DECISION_FRESH_START)
    }
}

fn read_official_store_override() -> Option<PathBuf> {
    let mut stores = Vec::new();
    if let Some(config_dir) = dirs::config_dir() {
        stores.push(
            config_dir
                .join("com.ccswitch.desktop")
                .join("app_paths.json"),
        );
    }
    if let Some(data_dir) = dirs::data_dir() {
        stores.push(data_dir.join("com.ccswitch.desktop").join("app_paths.json"));
    }

    stores.into_iter().find_map(|path| {
        let bytes = std::fs::read(path).ok()?;
        let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        value
            .get("app_config_dir_override")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
    })
}

fn fingerprint_path(path: &Path) -> Result<SourceFingerprint, AppError> {
    let mut hasher = Sha256::new();
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            hasher.update(b"missing\0");
            hasher.update(path.to_string_lossy().as_bytes());
            return Ok(SourceFingerprint {
                digest: format!("{:x}", hasher.finalize()),
            });
        }
        Err(error) => return Err(AppError::io(path, error)),
    };

    // Never follow links while fingerprinting an external input. Apart from
    // avoiding cycles, this preserves the link itself and keeps a retargeted
    // link observable without recursively reading an unrelated tree.
    if metadata.file_type().is_symlink() {
        hasher.update(b"symlink\0");
        let target = fs::read_link(path).map_err(|error| AppError::io(path, error))?;
        hasher.update(target.to_string_lossy().as_bytes());
    } else if metadata.is_file() {
        hasher.update(b"file\0");
        hasher.update(std::fs::read(path).map_err(|error| AppError::io(path, error))?);
    } else if metadata.is_dir() {
        hasher.update(b"directory\0");
        let mut entries = Vec::new();
        collect_fingerprint_files(path, path, &mut entries)?;
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        for (relative, digest) in entries {
            hasher.update(relative.to_string_lossy().as_bytes());
            hasher.update([0]);
            hasher.update(digest.as_bytes());
            hasher.update([0]);
        }
    } else {
        hasher.update(b"other\0");
    }

    Ok(SourceFingerprint {
        digest: format!("{:x}", hasher.finalize()),
    })
}

fn fingerprint_sqlite_source(path: &Path) -> Result<SourceFingerprint, AppError> {
    let mut hasher = Sha256::new();
    hasher.update(b"sqlite-source\0");
    for suffix in ["", "-wal", "-journal"] {
        let sidecar = if suffix.is_empty() {
            path.to_path_buf()
        } else {
            PathBuf::from(format!("{}{}", path.to_string_lossy(), suffix))
        };
        hasher.update(suffix.as_bytes());
        hasher.update([0]);
        hasher.update(fingerprint_path(&sidecar)?.digest.as_bytes());
        hasher.update([0]);
    }
    Ok(SourceFingerprint {
        digest: format!("{:x}", hasher.finalize()),
    })
}

fn collect_fingerprint_files(
    root: &Path,
    current: &Path,
    output: &mut Vec<(PathBuf, String)>,
) -> Result<(), AppError> {
    let entries = fs::read_dir(current).map_err(|error| AppError::io(current, error))?;
    for entry in entries {
        let entry = entry.map_err(|error| AppError::io(current, error))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| AppError::io(&path, error))?;
        if file_type.is_symlink() {
            let digest = fingerprint_path(&path)?.digest;
            output.push((
                path.strip_prefix(root).unwrap_or(&path).to_path_buf(),
                digest,
            ));
        } else if file_type.is_dir() {
            collect_fingerprint_files(root, &path, output)?;
        } else if file_type.is_file() {
            let bytes = fs::read(&path).map_err(|error| AppError::io(&path, error))?;
            let mut hasher = Sha256::new();
            hasher.update(bytes);
            output.push((
                path.strip_prefix(root).unwrap_or(&path).to_path_buf(),
                format!("{:x}", hasher.finalize()),
            ));
        }
    }
    Ok(())
}

fn external_source_candidates(source_path: &Path) -> Vec<PathBuf> {
    let Some(directory) = source_path.parent() else {
        return Vec::new();
    };
    let mut candidates = [
        "settings.json",
        "codex_oauth_auth.json",
        "copilot_auth.json",
        "skills.json",
        "skills",
        "mcp.json",
    ]
    .into_iter()
    .map(|name| directory.join(name))
    .collect::<Vec<_>>();
    candidates.push(crate::config::get_home_dir().join(".agents").join("skills"));
    candidates
}

fn fingerprint_external_candidates(
    source_path: &Path,
) -> Result<Vec<ExternalFingerprint>, AppError> {
    external_source_candidates(source_path)
        .into_iter()
        .map(|path| {
            Ok(ExternalFingerprint {
                fingerprint: fingerprint_path(&path)?,
                path,
            })
        })
        .collect()
}

fn verify_source_fingerprints(source: &OfficialSource) -> Result<(), AppError> {
    let current = match source.format {
        OfficialSourceFormat::Sqlite => fingerprint_sqlite_source(&source.path)?,
        OfficialSourceFormat::LegacyJson => fingerprint_path(&source.path)?,
    };
    if current.digest != source.fingerprint.digest {
        return Err(AppError::InvalidInput(
            "Official source changed during migration; close official CC Switch and retry"
                .to_string(),
        ));
    }
    for expected in &source.external_fingerprints {
        let current = fingerprint_path(&expected.path)?;
        if current.digest != expected.fingerprint.digest {
            return Err(AppError::InvalidInput(
                "Official external migration input changed; close official CC Switch and retry"
                    .to_string(),
            ));
        }
    }
    Ok(())
}

fn read_external_final_files(
    source: &OfficialSource,
    metadata: &mut SnapshotMigrationMetadata,
) -> Result<Vec<FinalFileArtifact>, AppError> {
    let Some(source_dir) = source.path.parent() else {
        return Ok(Vec::new());
    };
    let mut artifacts = Vec::new();
    let settings_path = source_dir.join("settings.json");
    // 官方母本的 Skill 文件不再复制进 Lite 私有目录
    let uses_unified_skills = true;
    if settings_path.is_file() {
        let bytes =
            fs::read(&settings_path).map_err(|error| AppError::io(&settings_path, error))?;
        let mut settings: crate::settings::AppSettings = serde_json::from_slice(&bytes)
            .map_err(|_| AppError::Config("Invalid JSON at external settings.json".to_string()))?;
        if let Some(webdav) = settings.webdav_sync.as_mut() {
            webdav.remote_root = crate::identity::DEFAULT_WEBDAV_ROOT.to_string();
            webdav.status = crate::settings::WebDavSyncStatus::default();
        }
        let bytes = serde_json::to_vec_pretty(&settings).map_err(|_| {
            AppError::Config("Failed to normalize external settings.json".to_string())
        })?;
        artifacts.push(FinalFileArtifact {
            relative_path: PathBuf::from("settings.json"),
            bytes,
        });
    }

    for (file_name, store_kind) in [
        ("codex_oauth_auth.json", "codex"),
        ("copilot_auth.json", "copilot"),
    ] {
        let path = source_dir.join(file_name);
        if !path.is_file() {
            continue;
        }
        let bytes = normalize_oauth_store(&path, store_kind, metadata)?;
        artifacts.push(FinalFileArtifact {
            relative_path: PathBuf::from(file_name),
            bytes,
        });
    }

    if !uses_unified_skills {
        let skills_dir = source_dir.join("skills");
        if skills_dir.is_dir() {
            collect_final_skill_files(&skills_dir, &skills_dir, &mut artifacts, metadata)?;
        }
    }
    Ok(artifacts)
}

fn normalize_oauth_store(
    path: &Path,
    store_kind: &str,
    metadata: &mut SnapshotMigrationMetadata,
) -> Result<Vec<u8>, AppError> {
    let bytes = fs::read(path).map_err(|error| AppError::io(path, error))?;
    let mut value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| {
        AppError::Config(format!("Invalid JSON at external {store_kind} OAuth store"))
    })?;
    let object = value.as_object_mut().ok_or_else(|| {
        AppError::Config(format!(
            "Invalid object at external {store_kind} OAuth store"
        ))
    })?;

    if store_kind == "copilot" && object.get("accounts").is_none() {
        if let Some(github_token) = object
            .get("github_token")
            .and_then(serde_json::Value::as_str)
            .filter(|token| !token.trim().is_empty())
            .map(str::to_string)
        {
            let authenticated_at = object
                .get("authenticated_at")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or_default();
            metadata.oauth_accounts_imported += 1;
            metadata.oauth_relogin_required = true;
            return serde_json::to_vec_pretty(&serde_json::json!({
                "version": 3,
                "accounts": {
                    "0": {
                        "github_token": github_token,
                        "user": {
                            "login": "github.com",
                            "id": 0,
                            "avatar_url": null
                        },
                        "authenticated_at": authenticated_at,
                        "github_domain": "github.com",
                        "needs_relogin": true
                    }
                },
                "default_account_id": "0",
                "migrationOrigin": "official-cc-switch"
            }))
            .map_err(|_| AppError::Config("Failed to normalize copilot OAuth store".to_string()));
        }
    }

    let account_count = object
        .get("accounts")
        .and_then(serde_json::Value::as_object)
        .map(serde_json::Map::len)
        .unwrap_or_else(|| {
            if store_kind == "copilot"
                && object
                    .get("github_token")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|token| !token.trim().is_empty())
            {
                1
            } else {
                0
            }
        });
    if store_kind == "copilot" && account_count == 1 && object.get("accounts").is_none() {
        metadata.oauth_relogin_required = true;
    }
    metadata.oauth_accounts_imported += account_count;
    object.insert(
        "migrationOrigin".to_string(),
        serde_json::Value::String("official-cc-switch".to_string()),
    );

    serde_json::to_vec_pretty(&value)
        .map_err(|_| AppError::Config(format!("Failed to normalize {store_kind} OAuth store")))
}

fn collect_final_skill_files(
    root: &Path,
    current: &Path,
    artifacts: &mut Vec<FinalFileArtifact>,
    metadata: &mut SnapshotMigrationMetadata,
) -> Result<(), AppError> {
    let mut entries = fs::read_dir(current)
        .map_err(|error| AppError::io(current, error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| AppError::io(current, error))?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|_| AppError::Config("Invalid Skill source path".to_string()))?;
        let file_type = entry
            .file_type()
            .map_err(|error| AppError::io(&path, error))?;
        if file_type.is_symlink() {
            metadata
                .omitted_field_paths
                .push(format!("skills.{}", relative.to_string_lossy()));
            continue;
        }
        if file_type.is_dir() {
            collect_final_skill_files(root, &path, artifacts, metadata)?;
        } else if file_type.is_file() {
            artifacts.push(FinalFileArtifact {
                relative_path: PathBuf::from("skills").join(relative),
                bytes: fs::read(&path).map_err(|error| AppError::io(&path, error))?,
            });
        }
    }
    Ok(())
}

fn legacy_json_has_user_data(value: &serde_json::Value) -> bool {
    let Some(root) = value.as_object() else {
        return false;
    };
    for app_type in [
        "claude",
        "claude-desktop",
        "claudeDesktop",
        "codex",
        "gemini",
        "opencode",
        "openclaw",
        "hermes",
    ] {
        let Some(manager) = root.get(app_type).and_then(serde_json::Value::as_object) else {
            continue;
        };
        if manager
            .get("providers")
            .and_then(serde_json::Value::as_object)
            .map(|providers| !providers.is_empty())
            .unwrap_or(false)
            || manager
                .get("current")
                .and_then(serde_json::Value::as_str)
                .map(|current| !current.trim().is_empty())
                .unwrap_or(false)
        {
            return true;
        }
    }

    ["mcp", "skills", "common_config_snippets"]
        .into_iter()
        .filter_map(|key| root.get(key))
        .any(json_value_has_content)
}

fn json_value_has_content(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(value) => *value,
        serde_json::Value::Number(_) => true,
        serde_json::Value::String(value) => !value.trim().is_empty(),
        serde_json::Value::Array(values) => values.iter().any(json_value_has_content),
        serde_json::Value::Object(values) => values.values().any(json_value_has_content),
    }
}

impl Database {
    pub fn is_empty_for_official_migration(&self) -> Result<bool, AppError> {
        let conn = lock_conn!(self.conn);
        destination_is_empty(&conn)
    }
}

fn open_read_only(path: &Path) -> Result<Connection, AppError> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)
        .map_err(|error| safe_source_error("open SQLite source", error))?;
    conn.execute_batch("PRAGMA query_only = ON;")
        .map_err(|error| safe_source_error("enable read-only mode", error))?;
    Ok(conn)
}

fn safe_source_error(context: &str, error: rusqlite::Error) -> AppError {
    AppError::Database(format!("Official source {context} failed: {error}"))
}

fn table_exists(conn: &Connection, table: &str) -> Result<bool, AppError> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [table],
        |row| row.get(0),
    )
    .map_err(|error| safe_source_error("table inspection", error))
}

fn table_columns(conn: &Connection, table: &str) -> Result<HashSet<String>, AppError> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info(\"{table}\")"))
        .map_err(|error| safe_source_error("column inspection", error))?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|error| safe_source_error("column inspection", error))?;
    rows.collect::<Result<HashSet<_>, _>>()
        .map_err(|error| safe_source_error("column inspection", error))
}

fn source_has_user_data(conn: &Connection, source_path: &Path) -> Result<bool, AppError> {
    if table_exists(conn, "providers")? {
        let columns = table_columns(conn, "providers")?;
        if columns.contains("id") {
            let current_expr = if columns.contains("is_current") {
                "COALESCE(is_current, 0)"
            } else {
                "0"
            };
            let mut stmt = conn
                .prepare(&format!("SELECT id, {current_expr} FROM providers"))
                .map_err(|error| safe_source_error("provider inspection", error))?;
            let rows = stmt
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
                })
                .map_err(|error| safe_source_error("provider inspection", error))?;
            for row in rows {
                let (id, is_current) =
                    row.map_err(|error| safe_source_error("provider inspection", error))?;
                if is_current || !crate::database::is_official_seed_id(&id) {
                    return Ok(true);
                }
            }
        }
    }

    if read_setting(conn, "universal_providers")?
        .map(|value| json_object_is_nonempty(&value, "settings.universal_providers"))
        .transpose()
        .map(|value| value.unwrap_or(false))?
    {
        return Ok(true);
    }

    for table in ["mcp_servers", "skills"] {
        if table_exists(conn, table)? {
            let count: i64 = conn
                .query_row(&format!("SELECT COUNT(*) FROM \"{table}\""), [], |row| {
                    row.get(0)
                })
                .map_err(|error| safe_source_error("user-data inspection", error))?;
            if count > 0 {
                return Ok(true);
            }
        }
    }

    if table_exists(conn, "skill_repos")? {
        let defaults = crate::services::skill::SkillStore::default()
            .repos
            .into_iter()
            .map(|repo| (repo.owner, repo.name, repo.branch, repo.enabled))
            .collect::<HashSet<_>>();
        let mut stmt = conn
            .prepare("SELECT owner, name, branch, enabled FROM skill_repos")
            .map_err(|error| safe_source_error("user-data inspection", error))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, bool>(3)?,
                ))
            })
            .map_err(|error| safe_source_error("user-data inspection", error))?;
        for row in rows {
            if !defaults
                .contains(&row.map_err(|error| safe_source_error("user-data inspection", error))?)
            {
                return Ok(true);
            }
        }
    }

    if table_exists(conn, "common_config_profiles")? {
        let mut stmt = conn
            .prepare("SELECT id, content, is_default FROM common_config_profiles")
            .map_err(|error| safe_source_error("user-data inspection", error))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, bool>(2)?,
                ))
            })
            .map_err(|error| safe_source_error("user-data inspection", error))?;
        for row in rows {
            let (id, content, is_default) =
                row.map_err(|error| safe_source_error("user-data inspection", error))?;
            let expected = match id.as_str() {
                "claude-default" => Some(r#"{"includeCoAuthoredBy":false}"#),
                "codex-default" => Some(""),
                "gemini-default" => Some("{}"),
                _ => None,
            };
            if expected != Some(content.as_str()) || !is_default {
                return Ok(true);
            }
        }
    }

    if table_exists(conn, "proxy_config")? {
        let proxy_columns = table_columns(conn, "proxy_config")?;
        let required_proxy_columns = [
            "proxy_enabled",
            "listen_address",
            "listen_port",
            "enable_logging",
            "enabled",
            "auto_failover_enabled",
            "max_retries",
            "streaming_first_byte_timeout",
            "streaming_idle_timeout",
            "non_streaming_timeout",
            "circuit_failure_threshold",
            "circuit_success_threshold",
            "circuit_timeout_seconds",
            "circuit_error_rate_threshold",
            "circuit_min_requests",
            "default_cost_multiplier",
            "pricing_model_source",
        ];
        if required_proxy_columns
            .iter()
            .any(|column| !proxy_columns.contains(*column))
        {
            let count: i64 = conn
                .query_row("SELECT COUNT(*) FROM proxy_config", [], |row| row.get(0))
                .map_err(|error| safe_source_error("user-data inspection", error))?;
            if count > 0 {
                return Ok(true);
            }
        } else {
            let live_takeover = select_column(&proxy_columns, "live_takeover_active", "0");
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT proxy_enabled, listen_address, listen_port, enable_logging, enabled,
                        auto_failover_enabled, max_retries, streaming_first_byte_timeout,
                        streaming_idle_timeout, non_streaming_timeout, circuit_failure_threshold,
                        circuit_success_threshold, circuit_timeout_seconds,
                        circuit_error_rate_threshold, circuit_min_requests,
                        default_cost_multiplier, pricing_model_source, {live_takeover}
                 FROM proxy_config"
                ))
                .map_err(|error| safe_source_error("user-data inspection", error))?;
            let rows = stmt
                .query_map([], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, i64>(6)?,
                        row.get::<_, i64>(7)?,
                        row.get::<_, i64>(8)?,
                        row.get::<_, i64>(9)?,
                        row.get::<_, i64>(10)?,
                        row.get::<_, i64>(11)?,
                        row.get::<_, i64>(12)?,
                        row.get::<_, f64>(13)?,
                        row.get::<_, i64>(14)?,
                        row.get::<_, String>(15)?,
                        row.get::<_, String>(16)?,
                        row.get::<_, i64>(17).unwrap_or(0),
                    ))
                })
                .map_err(|error| safe_source_error("user-data inspection", error))?;
            for row in rows {
                let (
                    proxy_enabled,
                    listen_address,
                    listen_port,
                    enable_logging,
                    enabled,
                    auto_failover_enabled,
                    max_retries,
                    first_byte,
                    idle,
                    non_streaming,
                    failure_threshold,
                    success_threshold,
                    circuit_timeout,
                    error_rate,
                    min_requests,
                    multiplier,
                    pricing_source,
                    live_takeover,
                ) = row.map_err(|error| safe_source_error("user-data inspection", error))?;
                if proxy_enabled != 0
                    || listen_address != "127.0.0.1"
                    || listen_port != 15721
                    || enable_logging != 1
                    || enabled != 0
                    || auto_failover_enabled != 0
                    || max_retries != 3
                    || first_byte != 60
                    || idle != 120
                    || non_streaming != 600
                    || failure_threshold != 4
                    || success_threshold != 2
                    || circuit_timeout != 60
                    || (error_rate - 0.6).abs() > f64::EPSILON
                    || min_requests != 10
                    || multiplier != "1"
                    || pricing_source != "response"
                    || live_takeover != 0
                {
                    return Ok(true);
                }
            }
        }
    }

    if table_exists(conn, "settings")? {
        let mut stmt = conn
            .prepare("SELECT key, value FROM settings")
            .map_err(|error| safe_source_error("user-data inspection", error))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|error| safe_source_error("user-data inspection", error))?;
        for row in rows {
            let (key, value) =
                row.map_err(|error| safe_source_error("user-data inspection", error))?;
            if is_migratable_setting_key(&key)
                || key.starts_with("common_config_")
                || (key == "universal_providers" && json_object_is_nonempty(&value, &key)?)
            {
                return Ok(true);
            }
        }
    }

    for path in external_source_candidates(source_path) {
        if !path.exists() {
            continue;
        }
        if path.is_file() {
            if path.file_name().and_then(|name| name.to_str()) == Some("settings.json") {
                let bytes = fs::read(&path).map_err(|error| AppError::io(&path, error))?;
                match serde_json::from_slice::<crate::settings::AppSettings>(&bytes) {
                    Ok(settings) => {
                        let current = serde_json::to_value(settings).ok();
                        let default =
                            serde_json::to_value(crate::settings::AppSettings::default()).ok();
                        if current != default {
                            return Ok(true);
                        }
                    }
                    Err(_) => return Ok(true),
                }
            } else if fs::metadata(&path)
                .map(|metadata| metadata.len() > 0)
                .unwrap_or(false)
            {
                return Ok(true);
            }
        } else if path.is_dir()
            && fs::read_dir(&path)
                .ok()
                .and_then(|mut entries| entries.next())
                .is_some()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn destination_is_empty(conn: &Connection) -> Result<bool, AppError> {
    let mut stmt = conn
        .prepare("SELECT id, is_current FROM providers")
        .map_err(|error| AppError::Database(error.to_string()))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
        })
        .map_err(|error| AppError::Database(error.to_string()))?;
    for row in rows {
        let (id, is_current) = row.map_err(|error| AppError::Database(error.to_string()))?;
        if is_current || !crate::database::is_official_seed_id(&id) {
            return Ok(false);
        }
    }

    for table in ["mcp_servers", "skills", "prompts"] {
        let count: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .map_err(|error| AppError::Database(error.to_string()))?;
        if count > 0 {
            return Ok(false);
        }
    }

    if let Some(value) = read_setting(conn, "universal_providers")? {
        if json_object_is_nonempty(&value, "settings.universal_providers")? {
            return Ok(false);
        }
    }

    let mut settings = conn
        .prepare("SELECT key, value FROM settings")
        .map_err(|error| AppError::Database(error.to_string()))?;
    let settings_rows = settings
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|error| AppError::Database(error.to_string()))?;
    for row in settings_rows {
        let (key, value) = row.map_err(|error| AppError::Database(error.to_string()))?;
        if key == "universal_providers" && !json_object_is_nonempty(&value, &key)? {
            continue;
        }
        if !is_generated_destination_setting(&key) {
            return Ok(false);
        }
    }

    let default_repositories = crate::services::skill::SkillStore::default()
        .repos
        .into_iter()
        .map(|repo| (repo.owner, repo.name, repo.branch, repo.enabled))
        .collect::<HashSet<_>>();
    let mut repositories = conn
        .prepare("SELECT owner, name, branch, enabled FROM skill_repos")
        .map_err(|error| AppError::Database(error.to_string()))?;
    let repository_rows = repositories
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, bool>(3)?,
            ))
        })
        .map_err(|error| AppError::Database(error.to_string()))?;
    for row in repository_rows {
        let repository = row.map_err(|error| AppError::Database(error.to_string()))?;
        if !default_repositories.contains(&repository) {
            return Ok(false);
        }
    }

    let expected_profiles = HashMap::from([
        (
            "claude-default",
            (
                "claude",
                "default",
                r#"{"includeCoAuthoredBy":false}"#,
                true,
            ),
        ),
        ("codex-default", ("codex", "default", "", true)),
        ("gemini-default", ("gemini", "default", "{}", true)),
        // 供应商级 default 档案种子（ADR 0006）：自动生成默认记录，不影响空实例判定
        ("codex-provider-default", ("codex", "default", "", true)),
    ]);
    let mut profiles = conn
        .prepare("SELECT id, app_type, name, content, is_default FROM common_config_profiles")
        .map_err(|error| AppError::Database(error.to_string()))?;
    let profile_rows = profiles
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, bool>(4)?,
            ))
        })
        .map_err(|error| AppError::Database(error.to_string()))?;
    for row in profile_rows {
        let (id, app_type, name, content, is_default) =
            row.map_err(|error| AppError::Database(error.to_string()))?;
        if expected_profiles.get(id.as_str())
            != Some(&(
                app_type.as_str(),
                name.as_str(),
                content.as_str(),
                is_default,
            ))
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn is_generated_destination_setting(key: &str) -> bool {
    matches!(
        key,
        "official_providers_seeded"
            | "skills_ssot_migration_pending"
            | "skills_ssot_migration_snapshot"
            | "common_config_legacy_migrated_v1"
            | "claude_desktop_gateway_token"
    ) || key.starts_with("common_config_migration_report_")
}

fn read_setting(conn: &Connection, key: &str) -> Result<Option<String>, AppError> {
    if !table_exists(conn, "settings")? {
        return Ok(None);
    }
    conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
        row.get(0)
    })
    .optional()
    .map_err(|error| safe_source_error("settings read", error))
}

fn json_object_is_nonempty(value: &str, field_path: &str) -> Result<bool, AppError> {
    let parsed: serde_json::Value = serde_json::from_str(value)
        .map_err(|_| AppError::Config(format!("Invalid JSON at {field_path}")))?;
    Ok(parsed
        .as_object()
        .map(|object| !object.is_empty())
        .unwrap_or(false))
}

fn required_columns(columns: &HashSet<String>, names: &[&str]) -> Result<(), AppError> {
    for name in names {
        if !columns.contains(*name) {
            return Err(AppError::Database(format!(
                "Official source is missing providers.{name}"
            )));
        }
    }
    Ok(())
}

fn select_column(columns: &HashSet<String>, name: &str, fallback: &str) -> String {
    if columns.contains(name) {
        format!("\"{name}\"")
    } else {
        format!("{fallback} AS \"{name}\"")
    }
}

fn read_sqlite_snapshot(source: &OfficialSource) -> Result<SourceSnapshot, AppError> {
    let mut conn = open_read_only(&source.path)?;
    let tx = conn
        .transaction()
        .map_err(|error| safe_source_error("read transaction", error))?;
    let schema_version: i32 = tx
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| safe_source_error("schema version", error))?;
    if source.schema_version != Some(schema_version) {
        return Err(AppError::Database(
            "Official source schema changed before migration".to_string(),
        ));
    }

    // Keep one named adapter per supported upstream schema. The adapters share
    // the normalized row reader, but the dispatch is explicit so a future
    // schema cannot silently fall through to guessed fields.
    let mut snapshot = match schema_version {
        1 => read_sqlite_v1_snapshot(&tx)?,
        2 => read_sqlite_v2_snapshot(&tx)?,
        3 => read_sqlite_v3_snapshot(&tx)?,
        4 => read_sqlite_v4_snapshot(&tx)?,
        5 => read_sqlite_v5_snapshot(&tx)?,
        6 => read_sqlite_v6_snapshot(&tx)?,
        7 => read_sqlite_v7_snapshot(&tx)?,
        8 => read_sqlite_v8_snapshot(&tx)?,
        9 => read_sqlite_v9_snapshot(&tx)?,
        10 => read_sqlite_v10_snapshot(&tx)?,
        11 => read_sqlite_v11_snapshot(&tx)?,
        _ => {
            return Err(AppError::InvalidInput(
                "Official source schema changed to an unsupported version".to_string(),
            ));
        }
    };
    tx.commit()
        .map_err(|error| safe_source_error("read transaction commit", error))?;

    snapshot.final_files = read_external_final_files(source, &mut snapshot.metadata)?;

    Ok(snapshot)
}

fn read_sqlite_v1_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v2_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v3_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v4_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v5_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v6_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v7_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v8_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v9_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v10_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_v11_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    read_sqlite_normalized_snapshot(tx)
}

fn read_sqlite_normalized_snapshot(tx: &Transaction<'_>) -> Result<SourceSnapshot, AppError> {
    let providers = read_source_providers(tx)?;
    let mut endpoints = read_source_endpoints(tx)?;
    append_meta_endpoints(&providers, &mut endpoints)?;
    let universal_providers = read_setting(tx, "universal_providers")?;
    let universal_provider_count = universal_providers
        .as_deref()
        .map(|value| {
            let parsed: HashMap<String, crate::provider::UniversalProvider> =
                serde_json::from_str(value).map_err(|_| {
                    AppError::Config("Invalid JSON at settings.universal_providers".to_string())
                })?;
            Ok::<usize, AppError>(parsed.len())
        })
        .transpose()?
        .unwrap_or(0);

    let tables = read_source_tables(tx)?;
    let legacy_common_configs = tables
        .settings
        .iter()
        .filter_map(|(key, value)| {
            key.strip_prefix("common_config_")
                .filter(|app| matches!(*app, "claude" | "codex" | "gemini"))
                .map(|app| (app.to_string(), value.clone()))
        })
        .collect();

    Ok(SourceSnapshot {
        providers,
        endpoints,
        universal_providers,
        universal_provider_count,
        tables,
        legacy_common_configs,
        final_files: Vec::new(),
        metadata: SnapshotMigrationMetadata::default(),
    })
}

fn read_legacy_json_snapshot(source: &OfficialSource) -> Result<SourceSnapshot, AppError> {
    let bytes = fs::read(&source.path).map_err(|error| AppError::io(&source.path, error))?;
    let root: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|_| AppError::Config("Invalid JSON at legacy source root".to_string()))?;
    let root = root
        .as_object()
        .ok_or_else(|| AppError::Config("Invalid object at legacy source root".to_string()))?;

    let mut providers = Vec::new();
    let mut endpoints = Vec::new();
    let app_container = root
        .get("apps")
        .and_then(serde_json::Value::as_object)
        .unwrap_or(root);
    for raw_app_type in [
        "claude",
        "claude-desktop",
        "claudeDesktop",
        "claude_desktop",
        "codex",
        "gemini",
        "opencode",
        "openclaw",
        "hermes",
    ] {
        let Some(manager) = app_container
            .get(raw_app_type)
            .and_then(serde_json::Value::as_object)
        else {
            continue;
        };
        let app_type = normalize_legacy_app_type(raw_app_type);
        read_legacy_manager(app_type, manager, &mut providers, &mut endpoints)?;
    }

    // The oldest JSON layout was Claude-only and placed the manager at root.
    if providers.is_empty() && root.get("providers").is_some() {
        read_legacy_manager("claude", root, &mut providers, &mut endpoints)?;
    }

    let universal_value = root
        .get("universalProviders")
        .or_else(|| root.get("universal_providers"))
        .filter(|value| value.is_object())
        .cloned();
    let universal_provider_count = universal_value
        .as_ref()
        .and_then(serde_json::Value::as_object)
        .map(serde_json::Map::len)
        .unwrap_or(0);
    let universal_providers = universal_value
        .map(|value| serde_json::to_string(&value))
        .transpose()
        .map_err(|_| AppError::Config("Invalid JSON at legacy.universalProviders".to_string()))?;

    let mut snapshot = SourceSnapshot {
        providers,
        endpoints,
        universal_providers,
        universal_provider_count,
        tables: SourceTables::default(),
        legacy_common_configs: HashMap::new(),
        final_files: Vec::new(),
        metadata: SnapshotMigrationMetadata::default(),
    };
    populate_legacy_snapshot_tables(root, &mut snapshot)?;
    snapshot.final_files = read_external_final_files(source, &mut snapshot.metadata)?;
    Ok(snapshot)
}

fn legacy_value_to_sql(value: &serde_json::Value) -> SqlValue {
    match value {
        serde_json::Value::Null => SqlValue::Null,
        serde_json::Value::Bool(value) => SqlValue::Integer(bool_to_i64(*value)),
        serde_json::Value::Number(value) => value
            .as_i64()
            .map(SqlValue::Integer)
            .or_else(|| value.as_f64().map(SqlValue::Real))
            .unwrap_or_else(|| SqlValue::Text(value.to_string())),
        serde_json::Value::String(value) => SqlValue::Text(value.clone()),
        other => SqlValue::Text(other.to_string()),
    }
}

fn bool_to_i64(value: bool) -> i64 {
    if value {
        1
    } else {
        0
    }
}

fn legacy_string_or_json(value: &serde_json::Value) -> String {
    value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
}

fn populate_legacy_snapshot_tables(
    root: &serde_json::Map<String, serde_json::Value>,
    snapshot: &mut SourceSnapshot,
) -> Result<(), AppError> {
    let mcp_root = root
        .get("mcp")
        .or_else(|| root.get("mcpServers"))
        .or_else(|| root.get("mcp_servers"));
    if let Some(mcp) = mcp_root {
        let mut servers: HashMap<String, serde_json::Value> = HashMap::new();
        if let Some(unified) = mcp.get("servers").and_then(serde_json::Value::as_object) {
            servers.extend(
                unified
                    .iter()
                    .map(|(id, value)| (id.clone(), value.clone())),
            );
        } else if let Some(object) = mcp.as_object() {
            // Legacy JSON stored one server map per application.  Merge the
            // application flags into the first server definition encountered;
            // later definitions with the same id never replace its config.
            let app_layout = [
                "claude",
                "claude-desktop",
                "claudeDesktop",
                "claude_desktop",
                "codex",
                "gemini",
                "opencode",
                "openclaw",
                "hermes",
            ]
            .iter()
            .any(|app| object.contains_key(*app));

            if app_layout {
                for app_key in [
                    "claude",
                    "claude-desktop",
                    "claudeDesktop",
                    "claude_desktop",
                    "codex",
                    "gemini",
                    "opencode",
                    "openclaw",
                    "hermes",
                ] {
                    let Some(app_value) = object.get(app_key) else {
                        continue;
                    };
                    let Some(app_servers) = app_value
                        .get("servers")
                        .or(Some(app_value))
                        .and_then(serde_json::Value::as_object)
                    else {
                        continue;
                    };
                    let Some(enabled_key) = legacy_mcp_enabled_column(app_key) else {
                        continue;
                    };
                    for (id, value) in app_servers {
                        let enabled = value
                            .get("enabled")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(true);
                        let entry = servers.entry(id.clone()).or_insert_with(|| value.clone());
                        let entry_object = entry.as_object_mut().ok_or_else(|| {
                            AppError::Config(format!("Invalid legacy MCP server {id}"))
                        })?;
                        entry_object
                            .insert(enabled_key.to_string(), serde_json::Value::Bool(enabled));
                    }
                }
            } else {
                // A bare `mcpServers` map is the oldest Claude-oriented form.
                // Preserve each definition and make it available to Claude by
                // default when it carries no explicit application flags.
                for (id, value) in object {
                    let mut value = value.clone();
                    if let Some(entry) = value.as_object_mut() {
                        if !entry.keys().any(|key| key.starts_with("enabled_"))
                            && entry.get("apps").is_none()
                        {
                            entry.insert(
                                "enabled_claude".to_string(),
                                serde_json::Value::Bool(true),
                            );
                        }
                    }
                    servers.insert(id.clone(), value);
                }
            }
        }

        for (id, raw) in servers {
            let object = raw
                .as_object()
                .ok_or_else(|| AppError::Config(format!("Invalid legacy MCP server {id}")))?;
            let server = object
                .get("server")
                .or_else(|| object.get("config"))
                .cloned()
                .unwrap_or_else(|| raw.clone());
            let apps = object
                .get("apps")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({}));
            let enabled = |app: &str| {
                object
                    .get(&format!("enabled_{app}"))
                    .and_then(serde_json::Value::as_bool)
                    .or_else(|| apps.get(app).and_then(serde_json::Value::as_bool))
                    .unwrap_or(false)
            };
            let name = object
                .get("name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or(&id)
                .to_string();
            let row = SourceTableRow {
                columns: vec![
                    "id".to_string(),
                    "name".to_string(),
                    "server_config".to_string(),
                    "description".to_string(),
                    "homepage".to_string(),
                    "docs".to_string(),
                    "tags".to_string(),
                    "enabled_claude".to_string(),
                    "enabled_codex".to_string(),
                    "enabled_gemini".to_string(),
                    "enabled_opencode".to_string(),
                    "enabled_hermes".to_string(),
                ],
                values: vec![
                    SqlValue::Text(id),
                    SqlValue::Text(name),
                    SqlValue::Text(server.to_string()),
                    object
                        .get("description")
                        .map(legacy_value_to_sql)
                        .unwrap_or(SqlValue::Null),
                    object
                        .get("homepage")
                        .map(legacy_value_to_sql)
                        .unwrap_or(SqlValue::Null),
                    object
                        .get("docs")
                        .map(legacy_value_to_sql)
                        .unwrap_or(SqlValue::Null),
                    object
                        .get("tags")
                        .map(legacy_value_to_sql)
                        .unwrap_or_else(|| SqlValue::Text("[]".to_string())),
                    SqlValue::Integer(bool_to_i64(enabled("claude"))),
                    SqlValue::Integer(bool_to_i64(enabled("codex"))),
                    SqlValue::Integer(bool_to_i64(enabled("gemini"))),
                    SqlValue::Integer(bool_to_i64(enabled("opencode"))),
                    SqlValue::Integer(bool_to_i64(enabled("hermes"))),
                ],
            };
            snapshot.tables.mcp_servers.push(row);
        }
    }

    if let Some(skills) = root.get("skills").and_then(serde_json::Value::as_object) {
        if let Some(installed_skills) = skills.get("skills").and_then(serde_json::Value::as_object)
        {
            let mut imported: HashMap<String, LegacySkillAccumulator> = HashMap::new();
            for (raw_key, raw_state) in installed_skills {
                let Some(state) = raw_state.as_object() else {
                    continue;
                };
                if !state
                    .get("installed")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false)
                {
                    continue;
                }
                let Some((app_type, directory)) = legacy_skill_key(raw_key) else {
                    continue;
                };
                if directory.is_empty() {
                    continue;
                }
                let id = format!("local:{directory}");
                let installed_at = state
                    .get("installedAt")
                    .or_else(|| state.get("installed_at"))
                    .map(legacy_timestamp)
                    .unwrap_or(0);
                let entry = imported
                    .entry(id.clone())
                    .or_insert_with(|| LegacySkillAccumulator {
                        directory: directory.clone(),
                        installed_at,
                        apps: HashSet::new(),
                    });
                entry.installed_at = entry.installed_at.min(installed_at);
                entry.apps.insert(app_type.to_string());
            }

            for (id, skill) in imported {
                snapshot.tables.skills.push(SourceTableRow {
                    columns: vec![
                        "id".to_string(),
                        "name".to_string(),
                        "description".to_string(),
                        "directory".to_string(),
                        "repo_owner".to_string(),
                        "repo_name".to_string(),
                        "repo_branch".to_string(),
                        "readme_url".to_string(),
                        "enabled_claude".to_string(),
                        "enabled_codex".to_string(),
                        "enabled_gemini".to_string(),
                        "enabled_opencode".to_string(),
                        "enabled_hermes".to_string(),
                        "installed_at".to_string(),
                        "content_hash".to_string(),
                        "updated_at".to_string(),
                    ],
                    values: vec![
                        SqlValue::Text(id),
                        SqlValue::Text(skill.directory.clone()),
                        SqlValue::Null,
                        SqlValue::Text(skill.directory),
                        SqlValue::Null,
                        SqlValue::Null,
                        SqlValue::Text("main".to_string()),
                        SqlValue::Null,
                        SqlValue::Integer(bool_to_i64(skill.apps.contains("claude"))),
                        SqlValue::Integer(bool_to_i64(skill.apps.contains("codex"))),
                        SqlValue::Integer(bool_to_i64(skill.apps.contains("gemini"))),
                        SqlValue::Integer(bool_to_i64(skill.apps.contains("opencode"))),
                        SqlValue::Integer(bool_to_i64(skill.apps.contains("hermes"))),
                        SqlValue::Integer(skill.installed_at),
                        SqlValue::Null,
                        SqlValue::Integer(0),
                    ],
                });
            }
        }
        if let Some(repos) = skills.get("repos").and_then(serde_json::Value::as_array) {
            for repo in repos {
                let Some(object) = repo.as_object() else {
                    continue;
                };
                let Some(owner) = object.get("owner").and_then(serde_json::Value::as_str) else {
                    continue;
                };
                let Some(name) = object.get("name").and_then(serde_json::Value::as_str) else {
                    continue;
                };
                snapshot.tables.skill_repos.push(SourceTableRow {
                    columns: vec![
                        "owner".to_string(),
                        "name".to_string(),
                        "branch".to_string(),
                        "enabled".to_string(),
                    ],
                    values: vec![
                        SqlValue::Text(owner.to_string()),
                        SqlValue::Text(name.to_string()),
                        SqlValue::Text(
                            object
                                .get("branch")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or("main")
                                .to_string(),
                        ),
                        SqlValue::Integer(bool_to_i64(
                            object
                                .get("enabled")
                                .and_then(serde_json::Value::as_bool)
                                .unwrap_or(true),
                        )),
                    ],
                });
            }
        }
    }

    let snippets = root
        .get("common_config_snippets")
        .or_else(|| root.get("commonConfigSnippets"))
        .and_then(serde_json::Value::as_object);
    for app in ["claude", "codex", "gemini"] {
        let value = snippets
            .and_then(|object| object.get(app))
            .or_else(|| root.get(&format!("common_config_{app}")))
            .or_else(|| {
                (app == "claude")
                    .then(|| root.get("claude_common_config_snippet"))
                    .flatten()
            });
        if let Some(value) = value.and_then(serde_json::Value::as_str) {
            snapshot
                .legacy_common_configs
                .insert(app.to_string(), value.to_string());
        }
    }

    if let Some(settings) = root.get("settings").and_then(serde_json::Value::as_object) {
        for (raw_key, value) in settings {
            let key = match raw_key.as_str() {
                "globalProxyUrl" => "global_proxy_url",
                "rectifierConfig" => "rectifier_config",
                "optimizerConfig" => "optimizer_config",
                "copilotOptimizerConfig" => "copilot_optimizer_config",
                "logConfig" => "log_config",
                "streamCheckConfig" => "stream_check_config",
                other => other,
            };
            if is_migratable_setting_key(key) {
                snapshot
                    .tables
                    .settings
                    .push((key.to_string(), legacy_string_or_json(value)));
            }
        }
    }
    Ok(())
}

#[derive(Debug)]
struct LegacySkillAccumulator {
    directory: String,
    installed_at: i64,
    apps: HashSet<String>,
}

fn legacy_mcp_enabled_column(app_type: &str) -> Option<&'static str> {
    match normalize_legacy_app_type(app_type) {
        "claude" => Some("enabled_claude"),
        "codex" => Some("enabled_codex"),
        "gemini" => Some("enabled_gemini"),
        "opencode" => Some("enabled_opencode"),
        "hermes" => Some("enabled_hermes"),
        _ => None,
    }
}

fn legacy_skill_key(raw_key: &str) -> Option<(&'static str, String)> {
    let Some((prefix, directory)) = raw_key.split_once(':') else {
        return Some(("claude", raw_key.to_string()));
    };
    legacy_skill_app(prefix)
        .map(|app| (app, directory.to_string()))
        .or_else(|| Some(("claude", raw_key.to_string())))
}

fn legacy_skill_app(app_type: &str) -> Option<&'static str> {
    match normalize_legacy_app_type(app_type) {
        "claude" => Some("claude"),
        "codex" => Some("codex"),
        "gemini" => Some("gemini"),
        "opencode" => Some("opencode"),
        "hermes" => Some("hermes"),
        _ => None,
    }
}

fn legacy_timestamp(value: &serde_json::Value) -> i64 {
    if let Some(value) = value.as_i64() {
        return value;
    }
    if let Some(value) = value.as_u64() {
        return value.min(i64::MAX as u64) as i64;
    }
    value
        .as_str()
        .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.timestamp())
        .unwrap_or(0)
}

fn provider_row_field<'a>(row: &'a SourceTableRow, name: &str) -> Option<&'a SqlValue> {
    row.columns
        .iter()
        .position(|column| column == name)
        .and_then(|index| row.values.get(index))
}

fn provider_row_string(row: &SourceTableRow, name: &str) -> Option<String> {
    provider_row_field(row, name).and_then(sql_value_as_string)
}

fn set_provider_row_string(row: &mut SourceTableRow, name: &str, value: String) {
    if let Some(index) = row.columns.iter().position(|column| column == name) {
        if let Some(slot) = row.values.get_mut(index) {
            *slot = SqlValue::Text(value);
        }
    }
}

fn common_config_app_type(value: &str) -> Option<crate::app_config::AppType> {
    match value {
        "claude" => Some(crate::app_config::AppType::Claude),
        "codex" => Some(crate::app_config::AppType::Codex),
        "gemini" => Some(crate::app_config::AppType::Gemini),
        _ => None,
    }
}

fn append_omitted_paths(
    metadata: &mut SnapshotMigrationMetadata,
    paths: impl IntoIterator<Item = String>,
) {
    metadata.omitted_field_paths.extend(paths);
    metadata.omitted_field_paths.sort();
    metadata.omitted_field_paths.dedup();
}

fn set_provider_meta_flag(meta: &mut serde_json::Value, key: &str, value: bool) {
    if let Some(object) = meta.as_object_mut() {
        object.insert(key.to_string(), serde_json::Value::Bool(value));
    }
}

fn set_provider_meta_profile(meta: &mut serde_json::Value, profile_id: Option<&str>) {
    if let Some(object) = meta.as_object_mut() {
        match profile_id {
            Some(id) => {
                object.insert(
                    "commonConfigProfileId".to_string(),
                    serde_json::Value::String(id.to_string()),
                );
            }
            None => {
                object.remove("commonConfigProfileId");
                object.remove("common_config_profile_id");
            }
        }
    }
}

fn is_codex_reserved_provider_id(id: &str) -> bool {
    matches!(
        id.trim().to_ascii_lowercase().as_str(),
        "openai" | "ollama" | "lmstudio" | "oss" | "amazon-bedrock" | "ollama-chat"
    )
}

fn normalize_codex_source_provider(
    provider: &mut SourceProvider,
    metadata: &mut SnapshotMigrationMetadata,
) -> Result<(), AppError> {
    if provider.app_type != "codex" {
        return Ok(());
    }
    let mut settings: serde_json::Value =
        serde_json::from_str(&provider.settings_config).map_err(|_| {
            AppError::Config(format!(
                "Invalid JSON at providers[codex:{}].settings_config",
                provider.id
            ))
        })?;
    let auth = settings
        .get("auth")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    let api_key = crate::codex_config::extract_codex_auth_api_key(&auth);
    let oauth_shape = auth
        .get("auth_mode")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|mode| mode.eq_ignore_ascii_case("chatgpt"))
        || crate::codex_config::codex_auth_has_oauth_login_material(&auth);

    if api_key.is_none() && !oauth_shape {
        let config_text = settings
            .get("config")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        if let Some(config_text) = config_text {
            let parsed = config_text.parse::<toml::Value>().ok();
            let active_id = parsed
                .as_ref()
                .and_then(|value| value.get("model_provider"))
                .and_then(toml::Value::as_str)
                .map(str::to_owned);
            let known_third_party = active_id
                .as_deref()
                .map(|id| !is_codex_reserved_provider_id(id))
                .unwrap_or(false);
            if known_third_party {
                if let Some(token) =
                    crate::codex_config::extract_codex_experimental_bearer_token(&config_text)
                {
                    let auth_object = settings
                        .as_object_mut()
                        .expect("provider settings must be an object")
                        .entry("auth")
                        .or_insert_with(|| serde_json::json!({}));
                    auth_object["OPENAI_API_KEY"] = serde_json::Value::String(token);

                    // Remove the compatibility bearer field after normalizing
                    // it so Lite has one authoritative credential location.
                    if let Ok(mut doc) = config_text.parse::<toml_edit::DocumentMut>() {
                        doc.as_table_mut().remove("experimental_bearer_token");
                        if let Some(id) = active_id.as_deref() {
                            if let Some(table) = doc
                                .get_mut("model_providers")
                                .and_then(|item| item.as_table_mut())
                                .and_then(|table| table.get_mut(id))
                                .and_then(|item| item.as_table_mut())
                            {
                                table.remove("experimental_bearer_token");
                            }
                        }
                        settings["config"] = serde_json::Value::String(doc.to_string());
                    }
                }
            }
        }
    }

    let normalized_auth_key = settings
        .get("auth")
        .and_then(|value| value.get("OPENAI_API_KEY"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if normalized_auth_key.is_none() && !oauth_shape {
        let active_id = settings
            .get("config")
            .and_then(serde_json::Value::as_str)
            .and_then(|text| text.parse::<toml::Value>().ok())
            .and_then(|value| value.get("model_provider").cloned())
            .and_then(|value| value.as_str().map(str::to_string));
        if active_id
            .as_deref()
            .is_some_and(|id| !is_codex_reserved_provider_id(id))
        {
            metadata.needs_credential_count += 1;
            let mut meta: serde_json::Value =
                serde_json::from_str(&provider.meta).map_err(|_| {
                    AppError::Config(format!(
                        "Invalid JSON at providers[codex:{}].meta",
                        provider.id
                    ))
                })?;
            set_provider_meta_flag(&mut meta, "needsCredential", true);
            provider.meta = serde_json::to_string(&meta)
                .map_err(|_| AppError::Config("Invalid provider metadata".to_string()))?;
        }
    }

    provider.settings_config = serde_json::to_string(&settings)
        .map_err(|_| AppError::Config("Invalid Codex provider settings".to_string()))?;
    Ok(())
}

fn prepare_snapshot_for_import(snapshot: &mut SourceSnapshot) -> Result<(), AppError> {
    let mut profile_contents: HashMap<(String, String), String> = HashMap::new();
    let mut profile_originals: HashMap<(String, String), String> = HashMap::new();

    for row in &mut snapshot.tables.common_config_profiles {
        let Some(app_type) = provider_row_string(row, "app_type") else {
            continue;
        };
        let Some(app) = common_config_app_type(&app_type) else {
            append_omitted_paths(
                &mut snapshot.metadata,
                [format!("common_config_profiles[{app_type}]")],
            );
            continue;
        };
        let Some(id) = provider_row_string(row, "id") else {
            continue;
        };
        let Some(content) = provider_row_string(row, "content") else {
            continue;
        };
        let (safe, forbidden) =
            crate::services::provider::migrate_sanitize_legacy_common_config_content(
                &app, &content,
            )?;
        if !forbidden.is_empty() {
            append_omitted_paths(
                &mut snapshot.metadata,
                forbidden
                    .iter()
                    .map(|path| format!("common_config_profiles[{id}].{path}")),
            );
        }
        set_provider_row_string(row, "content", safe.clone());
        profile_contents.insert((app_type.clone(), id.clone()), safe);
        profile_originals.insert((app_type, id), content);
    }

    for (app_name, content) in snapshot.legacy_common_configs.clone() {
        let Some(app) = common_config_app_type(&app_name) else {
            continue;
        };
        let (safe, forbidden) =
            crate::services::provider::migrate_sanitize_legacy_common_config_content(
                &app, &content,
            )?;
        if !forbidden.is_empty() {
            append_omitted_paths(
                &mut snapshot.metadata,
                forbidden
                    .iter()
                    .map(|path| format!("common_config_{app_name}.{path}")),
            );
        }
        let id = format!("{app_name}-default");
        let row = SourceTableRow {
            columns: vec![
                "id".to_string(),
                "app_type".to_string(),
                "name".to_string(),
                "content".to_string(),
                "is_default".to_string(),
                "created_at".to_string(),
                "updated_at".to_string(),
            ],
            values: vec![
                SqlValue::Text(id.clone()),
                SqlValue::Text(app_name.clone()),
                SqlValue::Text("default".to_string()),
                SqlValue::Text(safe.clone()),
                SqlValue::Integer(1),
                SqlValue::Integer(0),
                SqlValue::Integer(0),
            ],
        };
        snapshot
            .tables
            .common_config_profiles
            .retain(|existing| provider_row_string(existing, "id").as_deref() != Some(id.as_str()));
        snapshot.tables.common_config_profiles.push(row);
        profile_contents.insert((app_name.clone(), id.clone()), safe);
        profile_originals.insert((app_name, id), content);
    }

    for provider in &mut snapshot.providers {
        normalize_codex_source_provider(provider, &mut snapshot.metadata)?;
        let Some(app) = common_config_app_type(&provider.app_type) else {
            continue;
        };
        let mut meta: serde_json::Value = serde_json::from_str(&provider.meta).map_err(|_| {
            AppError::Config(format!(
                "Invalid JSON at providers[{}:{}].meta",
                provider.app_type, provider.id
            ))
        })?;
        let explicit_enabled = meta
            .get("commonConfigEnabled")
            .or_else(|| meta.get("common_config_enabled"))
            .and_then(serde_json::Value::as_bool);
        let mut profile_id = provider.common_config_profile_id.clone().or_else(|| {
            meta.get("commonConfigProfileId")
                .or_else(|| meta.get("common_config_profile_id"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        });
        let app_name = provider.app_type.clone();
        let legacy_id = format!("{app_name}-default");
        if profile_id.is_none()
            && profile_contents.contains_key(&(app_name.clone(), legacy_id.clone()))
        {
            let settings: serde_json::Value = serde_json::from_str(&provider.settings_config)
                .map_err(|_| {
                    AppError::Config(format!(
                        "Invalid JSON at providers[{}:{}].settings_config",
                        provider.app_type, provider.id
                    ))
                })?;
            let safe = profile_contents
                .get(&(app_name.clone(), legacy_id.clone()))
                .expect("legacy profile was inserted");
            let structural =
                crate::services::provider::migrate_common_config_content_has_fields(&app, safe)
                    && crate::services::provider::provider_uses_common_config_for_migration(
                        &app, &settings, safe,
                    );
            let enabled = explicit_enabled.unwrap_or(structural);
            if enabled {
                profile_id = Some(legacy_id.clone());
            }
        }

        if let Some(id) = profile_id.clone() {
            let key = (app_name.clone(), id.clone());
            if let (Some(safe), Some(original)) =
                (profile_contents.get(&key), profile_originals.get(&key))
            {
                let mut settings: serde_json::Value =
                    serde_json::from_str(&provider.settings_config).map_err(|_| {
                        AppError::Config(format!(
                            "Invalid JSON at providers[{}:{}].settings_config",
                            provider.app_type, provider.id
                        ))
                    })?;
                let (_, forbidden) =
                    crate::services::provider::migrate_sanitize_legacy_common_config_content(
                        &app, original,
                    )?;
                if !forbidden.is_empty() {
                    settings =
                        crate::services::provider::migrate_materialize_legacy_forbidden_fields(
                            &app, &settings, original,
                        )?;
                }
                settings =
                    crate::services::provider::remove_common_config_from_settings_for_migration(
                        &app, &settings, safe,
                    )?;
                provider.settings_config = serde_json::to_string(&settings)
                    .map_err(|_| AppError::Config("Invalid provider settings".to_string()))?;
                provider.common_config_profile_id = Some(id.clone());
                set_provider_meta_profile(&mut meta, Some(&id));
                set_provider_meta_flag(&mut meta, "commonConfigEnabled", true);
            } else {
                provider.common_config_profile_id = None;
                set_provider_meta_profile(&mut meta, None);
                set_provider_meta_flag(&mut meta, "commonConfigEnabled", false);
                append_omitted_paths(
                    &mut snapshot.metadata,
                    [format!(
                        "providers[{}:{}].commonConfigProfileId",
                        provider.app_type, provider.id
                    )],
                );
            }
        } else if explicit_enabled == Some(false) {
            provider.common_config_profile_id = None;
            set_provider_meta_profile(&mut meta, None);
            set_provider_meta_flag(&mut meta, "commonConfigEnabled", false);
        }
        provider.meta = serde_json::to_string(&meta)
            .map_err(|_| AppError::Config("Invalid provider metadata".to_string()))?;
    }

    // Issue 028：把「未在任何应用中启用」的 MCP server 与 Skill 从导入集里移出，
    // 仅记下名称与计数（不含配置值）。剩下的 MCP 表导入降级为辅助元数据——
    // 不再携带 `server_config` 内容。
    filter_instanceless_mcp_servers(&mut snapshot.tables.mcp_servers, &mut snapshot.metadata);
    filter_instanceless_skills(&mut snapshot.tables.skills, &mut snapshot.metadata);
    // 同时丢掉这些 instanceless skill 对应的磁盘文件，避免拷贝进 Lite 私有目录。
    drop_final_files_for_instanceless_skills(
        &mut snapshot.final_files,
        &snapshot.metadata.skipped_skill_directories,
    );

    Ok(())
}

const MCP_ENABLED_COLUMNS: &[&str] = &[
    "enabled_claude",
    "enabled_codex",
    "enabled_gemini",
    "enabled_opencode",
    "enabled_hermes",
];

const SKILL_ENABLED_COLUMNS: &[&str] = &[
    "enabled_claude",
    "enabled_codex",
    "enabled_gemini",
    "enabled_opencode",
    "enabled_hermes",
];

/// 判断一行是否在任一应用里启用（enabled_* 全为 0/墓墓假时为 false）。
fn row_is_enabled_in_any_app(row: &SourceTableRow, columns: &[&str]) -> bool {
    columns.iter().any(|column| {
        provider_row_field(row, column)
            .and_then(sql_value_as_bool)
            .unwrap_or(false)
    })
}

fn filter_instanceless_mcp_servers(
    rows: &mut Vec<SourceTableRow>,
    metadata: &mut SnapshotMigrationMetadata,
) {
    let mut kept = Vec::with_capacity(rows.len());
    for mut row in rows.drain(..) {
        if !row_is_enabled_in_any_app(&row, MCP_ENABLED_COLUMNS) {
            if let Some(name) = provider_row_string(&row, "name") {
                metadata.skipped_mcp_names.push(name);
            }
            continue;
        }
        // AC4：MCP 表导入降级为辅助元数据——抽掉 server_config 内容（命令/参数/env），
        // 保留 name/description/homepage/docs/tags/enabled_* 等元数据。
        set_provider_row_string(&mut row, "server_config", "{}".to_string());
        kept.push(row);
    }
    metadata.skipped_mcp_names.sort();
    metadata.skipped_mcp_names.dedup();
    *rows = kept;
}

fn filter_instanceless_skills(
    rows: &mut Vec<SourceTableRow>,
    metadata: &mut SnapshotMigrationMetadata,
) {
    let mut kept = Vec::with_capacity(rows.len());
    for row in rows.drain(..) {
        if !row_is_enabled_in_any_app(&row, SKILL_ENABLED_COLUMNS) {
            if let Some(name) = provider_row_string(&row, "name") {
                metadata.skipped_skill_names.push(name);
            }
            // 记下该 instanceless skill 的目录，用于后续从 final_files 里删除对应文件。
            if let Some(directory) = provider_row_string(&row, "directory") {
                if !directory.is_empty() {
                    metadata.skipped_skill_directories.push(directory);
                }
            }
            continue;
        }
        kept.push(row);
    }
    metadata.skipped_skill_names.sort();
    metadata.skipped_skill_names.dedup();
    metadata.skipped_skill_directories.sort();
    metadata.skipped_skill_directories.dedup();
    *rows = kept;
}

/// 丢掉与 instanceless skill 对应的 skills/<directory>/... 文件。
fn drop_final_files_for_instanceless_skills(
    final_files: &mut Vec<FinalFileArtifact>,
    skipped_skill_directories: &[String],
) {
    if skipped_skill_directories.is_empty() {
        return;
    }
    final_files.retain(|artifact| {
        let mut components = artifact.relative_path.components();
        let first_is_skills = components
            .next()
            .is_some_and(|component| component.as_os_str() == "skills");
        if !first_is_skills {
            return true;
        }
        let dir_matches = components
            .next()
            .and_then(|component| component.as_os_str().to_str())
            .is_some_and(|dir| {
                skipped_skill_directories
                    .iter()
                    .any(|skipped| skipped == dir)
            });
        !dir_matches
    });
}

fn normalize_legacy_app_type(app_type: &str) -> &str {
    match app_type {
        "claudeDesktop" | "claude_desktop" => "claude-desktop",
        other => other,
    }
}

fn read_legacy_manager(
    app_type: &str,
    manager: &serde_json::Map<String, serde_json::Value>,
    providers: &mut Vec<SourceProvider>,
    endpoints: &mut Vec<SourceEndpoint>,
) -> Result<(), AppError> {
    let current = manager
        .get("current")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let Some(source_providers) = manager
        .get("providers")
        .and_then(serde_json::Value::as_object)
    else {
        return Ok(());
    };

    for (provider_key, value) in source_providers {
        let object = value.as_object().ok_or_else(|| {
            AppError::Config(format!(
                "Invalid object at {app_type}.providers[{provider_key}]"
            ))
        })?;
        let id = object
            .get("id")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(provider_key)
            .to_string();
        let name = object
            .get("name")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                AppError::Config(format!(
                    "Missing field at {app_type}.providers[{provider_key}].name"
                ))
            })?
            .to_string();
        let settings_config = object
            .get("settingsConfig")
            .or_else(|| object.get("settings_config"))
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        let settings_config = serde_json::to_string(&settings_config).map_err(|_| {
            AppError::Config(format!(
                "Invalid JSON at {app_type}.providers[{provider_key}].settingsConfig"
            ))
        })?;

        let mut meta_value = object
            .get("meta")
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        let common_config_profile_id = meta_value
            .get("commonConfigProfileId")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string);
        if let Some(meta) = meta_value.as_object_mut() {
            if let Some(custom_endpoints) = meta
                .remove("customEndpoints")
                .and_then(|value| value.as_object().cloned())
            {
                for (url, endpoint) in custom_endpoints {
                    let added_at = endpoint
                        .get("addedAt")
                        .or_else(|| endpoint.get("added_at"))
                        .and_then(serde_json::Value::as_i64);
                    endpoints.push(SourceEndpoint {
                        provider_id: id.clone(),
                        app_type: app_type.to_string(),
                        url,
                        added_at,
                    });
                }
            }
            meta.remove("commonConfigProfileId");
        }
        let meta = serde_json::to_string(&meta_value).map_err(|_| {
            AppError::Config(format!(
                "Invalid JSON at {app_type}.providers[{provider_key}].meta"
            ))
        })?;

        providers.push(SourceProvider {
            id: id.clone(),
            app_type: app_type.to_string(),
            name,
            settings_config,
            website_url: legacy_optional_string(object, "websiteUrl", "website_url"),
            category: legacy_optional_string(object, "category", "category"),
            created_at: legacy_optional_i64(object, "createdAt", "created_at"),
            sort_index: legacy_optional_i64(object, "sortIndex", "sort_index"),
            notes: legacy_optional_string(object, "notes", "notes"),
            meta,
            common_config_profile_id,
            is_current: current == id,
            in_failover_queue: object
                .get("inFailoverQueue")
                .or_else(|| object.get("in_failover_queue"))
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
        });
    }
    Ok(())
}

fn legacy_optional_string(
    object: &serde_json::Map<String, serde_json::Value>,
    primary: &str,
    alias: &str,
) -> Option<String> {
    object
        .get(primary)
        .or_else(|| object.get(alias))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

fn legacy_optional_i64(
    object: &serde_json::Map<String, serde_json::Value>,
    primary: &str,
    alias: &str,
) -> Option<i64> {
    object
        .get(primary)
        .or_else(|| object.get(alias))
        .and_then(serde_json::Value::as_i64)
}

fn read_source_providers(tx: &Transaction<'_>) -> Result<Vec<SourceProvider>, AppError> {
    if !table_exists(tx, "providers")? {
        return Ok(Vec::new());
    }
    let columns = table_columns(tx, "providers")?;
    required_columns(&columns, &["id", "app_type", "name", "settings_config"])?;
    let selected = [
        select_column(&columns, "id", "NULL"),
        select_column(&columns, "app_type", "NULL"),
        select_column(&columns, "name", "NULL"),
        select_column(&columns, "settings_config", "'{}'"),
        select_column(&columns, "website_url", "NULL"),
        select_column(&columns, "category", "NULL"),
        select_column(&columns, "created_at", "NULL"),
        select_column(&columns, "sort_index", "NULL"),
        select_column(&columns, "notes", "NULL"),
        select_column(&columns, "meta", "'{}'"),
        select_column(&columns, "common_config_profile_id", "NULL"),
        select_column(&columns, "is_current", "0"),
        select_column(&columns, "in_failover_queue", "0"),
    ];
    let sql = format!(
        "SELECT {} FROM providers ORDER BY app_type, COALESCE(sort_index, 2147483647), rowid",
        selected.join(", ")
    );
    let mut stmt = tx
        .prepare(&sql)
        .map_err(|error| safe_source_error("provider read", error))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(SourceProvider {
                id: row.get(0)?,
                app_type: row.get(1)?,
                name: row.get(2)?,
                settings_config: row.get(3)?,
                website_url: row.get(4)?,
                category: row.get(5)?,
                created_at: row.get(6)?,
                sort_index: row.get(7)?,
                notes: row.get(8)?,
                meta: row.get(9)?,
                common_config_profile_id: row.get(10)?,
                is_current: row.get(11)?,
                in_failover_queue: row.get(12)?,
            })
        })
        .map_err(|error| safe_source_error("provider read", error))?;
    let providers = rows
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| safe_source_error("provider read", error))?;

    for provider in &providers {
        serde_json::from_str::<serde_json::Value>(&provider.settings_config).map_err(|_| {
            AppError::Config(format!(
                "Invalid JSON at providers[{}:{}].settings_config",
                provider.app_type, provider.id
            ))
        })?;
        serde_json::from_str::<serde_json::Value>(&provider.meta).map_err(|_| {
            AppError::Config(format!(
                "Invalid JSON at providers[{}:{}].meta",
                provider.app_type, provider.id
            ))
        })?;
    }
    Ok(providers)
}

fn read_source_endpoints(tx: &Transaction<'_>) -> Result<Vec<SourceEndpoint>, AppError> {
    if !table_exists(tx, "provider_endpoints")? {
        return Ok(Vec::new());
    }
    let columns = table_columns(tx, "provider_endpoints")?;
    required_columns(&columns, &["provider_id", "app_type", "url"])?;
    let added_at = select_column(&columns, "added_at", "NULL");
    let sql = format!(
        "SELECT provider_id, app_type, url, {added_at} FROM provider_endpoints ORDER BY id"
    );
    let mut stmt = tx
        .prepare(&sql)
        .map_err(|error| safe_source_error("provider endpoint read", error))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(SourceEndpoint {
                provider_id: row.get(0)?,
                app_type: row.get(1)?,
                url: row.get(2)?,
                added_at: row.get(3)?,
            })
        })
        .map_err(|error| safe_source_error("provider endpoint read", error))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| safe_source_error("provider endpoint read", error))
}

fn append_meta_endpoints(
    providers: &[SourceProvider],
    endpoints: &mut Vec<SourceEndpoint>,
) -> Result<(), AppError> {
    for provider in providers {
        let mut meta: serde_json::Value = serde_json::from_str(&provider.meta).map_err(|_| {
            AppError::Config(format!(
                "Invalid JSON at providers[{}:{}].meta",
                provider.app_type, provider.id
            ))
        })?;
        let Some(custom) = meta
            .as_object_mut()
            .and_then(|object| object.remove("customEndpoints"))
            .or_else(|| {
                meta.as_object_mut()
                    .and_then(|object| object.remove("custom_endpoints"))
            })
        else {
            continue;
        };
        let Some(custom) = custom.as_object() else {
            continue;
        };
        for (url, value) in custom {
            let added_at = value
                .get("addedAt")
                .or_else(|| value.get("added_at"))
                .and_then(serde_json::Value::as_i64);
            if !endpoints.iter().any(|endpoint| {
                endpoint.provider_id == provider.id
                    && endpoint.app_type == provider.app_type
                    && endpoint.url == *url
            }) {
                endpoints.push(SourceEndpoint {
                    provider_id: provider.id.clone(),
                    app_type: provider.app_type.clone(),
                    url: url.clone(),
                    added_at,
                });
            }
        }
    }
    Ok(())
}

fn table_column_list(conn: &Connection, table: &str) -> Result<Vec<String>, AppError> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info(\"{table}\")"))
        .map_err(|error| safe_source_error("column inspection", error))?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|error| safe_source_error("column inspection", error))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| safe_source_error("column inspection", error))
}

fn sql_value_from_ref(value: ValueRef<'_>) -> SqlValue {
    match value {
        ValueRef::Null => SqlValue::Null,
        ValueRef::Integer(value) => SqlValue::Integer(value),
        ValueRef::Real(value) => SqlValue::Real(value),
        ValueRef::Text(value) => SqlValue::Text(String::from_utf8_lossy(value).into_owned()),
        ValueRef::Blob(value) => SqlValue::Blob(value.to_vec()),
    }
}

fn read_source_table_rows(
    tx: &Transaction<'_>,
    table: &str,
) -> Result<Vec<SourceTableRow>, AppError> {
    if !table_exists(tx, table)? {
        return Ok(Vec::new());
    }
    let columns = table_column_list(tx, table)?;
    if columns.is_empty() {
        return Ok(Vec::new());
    }
    let selected = columns
        .iter()
        .map(|column| format!("\"{column}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!("SELECT {selected} FROM \"{table}\"");
    let mut stmt = tx
        .prepare(&sql)
        .map_err(|error| safe_source_error("table read", error))?;
    let rows = stmt
        .query_map([], |row| {
            let mut values = Vec::with_capacity(columns.len());
            for index in 0..columns.len() {
                values.push(sql_value_from_ref(row.get_ref(index)?));
            }
            Ok(SourceTableRow {
                columns: columns.clone(),
                values,
            })
        })
        .map_err(|error| safe_source_error("table read", error))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| safe_source_error("table read", error))
}

fn read_source_tables(tx: &Transaction<'_>) -> Result<SourceTables, AppError> {
    let mut tables = SourceTables {
        mcp_servers: read_source_table_rows(tx, "mcp_servers")?,
        skills: normalize_source_skill_rows(read_source_table_rows(tx, "skills")?)?,
        skill_repos: read_source_table_rows(tx, "skill_repos")?,
        settings: Vec::new(),
        proxy_config: read_source_table_rows(tx, "proxy_config")?,
        model_pricing: read_source_table_rows(tx, "model_pricing")?,
        common_config_profiles: read_source_table_rows(tx, "common_config_profiles")?,
    };
    for row in read_source_table_rows(tx, "settings")? {
        let key = row
            .columns
            .iter()
            .position(|column| column == "key")
            .and_then(|index| row.values.get(index))
            .and_then(sql_value_as_string)
            .ok_or_else(|| {
                AppError::Config("Invalid settings.key in official source".to_string())
            })?;
        let value = row
            .columns
            .iter()
            .position(|column| column == "value")
            .and_then(|index| row.values.get(index))
            .and_then(sql_value_as_string)
            .ok_or_else(|| {
                AppError::Config(format!("Invalid settings[{key}].value in official source"))
            })?;
        tables.settings.push((key, value));
    }
    tables.proxy_config = normalize_source_proxy_rows(tx, tables.proxy_config, &tables.settings)?;
    Ok(tables)
}

fn normalize_source_proxy_rows(
    tx: &Transaction<'_>,
    rows: Vec<SourceTableRow>,
    settings: &[(String, String)],
) -> Result<Vec<SourceTableRow>, AppError> {
    let Some(first) = rows.first() else {
        return Ok(rows);
    };
    if first.columns.iter().any(|column| column == "app_type") {
        return Ok(rows);
    }
    if rows.len() != 1 {
        return Err(AppError::Config(
            "Invalid singleton proxy_config in official source".to_string(),
        ));
    }

    let circuit_rows = read_source_table_rows(tx, "circuit_breaker_config")?;
    let circuit = circuit_rows.first();
    let value = |row: Option<&SourceTableRow>, column: &str, fallback: SqlValue| {
        row.and_then(|row| provider_row_field(row, column))
            .cloned()
            .unwrap_or(fallback)
    };
    let setting_enabled = |key: &str| {
        settings
            .iter()
            .find(|(candidate, _)| candidate == key)
            .is_some_and(|(_, raw)| raw.eq_ignore_ascii_case("true") || raw == "1")
    };

    let columns = [
        "app_type",
        "proxy_enabled",
        "listen_address",
        "listen_port",
        "enable_logging",
        "enabled",
        "auto_failover_enabled",
        "max_retries",
        "streaming_first_byte_timeout",
        "streaming_idle_timeout",
        "non_streaming_timeout",
        "circuit_failure_threshold",
        "circuit_success_threshold",
        "circuit_timeout_seconds",
        "circuit_error_rate_threshold",
        "circuit_min_requests",
        "default_cost_multiplier",
        "pricing_model_source",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();

    Ok(["claude", "codex", "gemini"]
        .into_iter()
        .map(|app_type| SourceTableRow {
            columns: columns.clone(),
            values: vec![
                SqlValue::Text(app_type.to_string()),
                value(Some(first), "proxy_enabled", SqlValue::Integer(0)),
                value(
                    Some(first),
                    "listen_address",
                    SqlValue::Text("127.0.0.1".to_string()),
                ),
                value(Some(first), "listen_port", SqlValue::Integer(5000)),
                value(Some(first), "enable_logging", SqlValue::Integer(1)),
                SqlValue::Integer(0),
                SqlValue::Integer(i64::from(setting_enabled(&format!(
                    "auto_failover_enabled_{app_type}"
                )))),
                value(Some(first), "max_retries", SqlValue::Integer(3)),
                value(
                    Some(first),
                    "streaming_first_byte_timeout",
                    SqlValue::Integer(30),
                ),
                value(Some(first), "streaming_idle_timeout", SqlValue::Integer(60)),
                value(Some(first), "non_streaming_timeout", SqlValue::Integer(300)),
                value(circuit, "failure_threshold", SqlValue::Integer(5)),
                value(circuit, "success_threshold", SqlValue::Integer(2)),
                value(circuit, "timeout_seconds", SqlValue::Integer(60)),
                value(circuit, "error_rate_threshold", SqlValue::Real(0.5)),
                value(circuit, "min_requests", SqlValue::Integer(10)),
                value(
                    Some(first),
                    "default_cost_multiplier",
                    SqlValue::Text("1".to_string()),
                ),
                value(
                    Some(first),
                    "pricing_model_source",
                    SqlValue::Text("response".to_string()),
                ),
            ],
        })
        .collect())
}

fn normalize_source_skill_rows(rows: Vec<SourceTableRow>) -> Result<Vec<SourceTableRow>, AppError> {
    let Some(first) = rows.first() else {
        return Ok(rows);
    };
    if first.columns.iter().any(|column| column == "id") {
        return Ok(rows);
    }

    let is_v1 = first.columns.iter().any(|column| column == "key");
    let is_v2 = first.columns.iter().any(|column| column == "directory")
        && first.columns.iter().any(|column| column == "app_type");
    if !is_v1 && !is_v2 {
        return Err(AppError::Config(
            "Unsupported skills table shape in official source".to_string(),
        ));
    }

    let mut imported: HashMap<String, LegacySkillAccumulator> = HashMap::new();
    for row in rows {
        if !provider_row_field(&row, "installed")
            .and_then(sql_value_as_bool)
            .unwrap_or(false)
        {
            continue;
        }
        let (app_type, directory) = if is_v1 {
            let key = provider_row_field(&row, "key")
                .and_then(sql_value_as_string)
                .ok_or_else(|| {
                    AppError::Config("Invalid skills.key in official source".to_string())
                })?;
            legacy_skill_key(&key).ok_or_else(|| {
                AppError::Config("Invalid skills.key in official source".to_string())
            })?
        } else {
            let app_type = provider_row_field(&row, "app_type")
                .and_then(sql_value_as_string)
                .ok_or_else(|| {
                    AppError::Config("Invalid skills.app_type in official source".to_string())
                })?;
            let app_type = legacy_skill_app(&app_type).ok_or_else(|| {
                AppError::Config("Invalid skills.app_type in official source".to_string())
            })?;
            let directory = provider_row_field(&row, "directory")
                .and_then(sql_value_as_string)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    AppError::Config("Invalid skills.directory in official source".to_string())
                })?;
            (app_type, directory)
        };
        let installed_at = provider_row_field(&row, "installed_at")
            .and_then(sql_value_as_i64)
            .unwrap_or(0);
        let id = format!("local:{directory}");
        let entry = imported
            .entry(id)
            .or_insert_with(|| LegacySkillAccumulator {
                directory,
                installed_at,
                apps: HashSet::new(),
            });
        if installed_at != 0 && (entry.installed_at == 0 || installed_at < entry.installed_at) {
            entry.installed_at = installed_at;
        }
        entry.apps.insert(app_type.to_string());
    }

    Ok(imported
        .into_iter()
        .map(|(id, skill)| SourceTableRow {
            columns: vec![
                "id".to_string(),
                "name".to_string(),
                "directory".to_string(),
                "enabled_claude".to_string(),
                "enabled_codex".to_string(),
                "enabled_gemini".to_string(),
                "enabled_opencode".to_string(),
                "enabled_hermes".to_string(),
                "installed_at".to_string(),
            ],
            values: vec![
                SqlValue::Text(id),
                SqlValue::Text(skill.directory.clone()),
                SqlValue::Text(skill.directory),
                SqlValue::Integer(bool_to_i64(skill.apps.contains("claude"))),
                SqlValue::Integer(bool_to_i64(skill.apps.contains("codex"))),
                SqlValue::Integer(bool_to_i64(skill.apps.contains("gemini"))),
                SqlValue::Integer(bool_to_i64(skill.apps.contains("opencode"))),
                SqlValue::Integer(bool_to_i64(skill.apps.contains("hermes"))),
                SqlValue::Integer(skill.installed_at),
            ],
        })
        .collect())
}

fn sql_value_as_string(value: &SqlValue) -> Option<String> {
    match value {
        SqlValue::Text(value) => Some(value.clone()),
        SqlValue::Integer(value) => Some(value.to_string()),
        SqlValue::Real(value) => Some(value.to_string()),
        _ => None,
    }
}

fn sql_value_as_bool(value: &SqlValue) -> Option<bool> {
    match value {
        SqlValue::Integer(value) => Some(*value != 0),
        SqlValue::Real(value) => Some(*value != 0.0),
        SqlValue::Text(value) if value.eq_ignore_ascii_case("true") || value == "1" => Some(true),
        SqlValue::Text(value) if value.eq_ignore_ascii_case("false") || value == "0" => Some(false),
        _ => None,
    }
}

fn sql_value_as_i64(value: &SqlValue) -> Option<i64> {
    match value {
        SqlValue::Integer(value) => Some(*value),
        SqlValue::Real(value) => Some(*value as i64),
        SqlValue::Text(value) => value.parse().ok(),
        _ => None,
    }
}

fn has_current_selection_mismatch(snapshot: &SourceSnapshot) -> bool {
    snapshot
        .providers
        .iter()
        .filter(|provider| provider.is_current)
        .filter_map(|provider| {
            let app_type = match provider.app_type.as_str() {
                "claude" => Some(crate::app_config::AppType::Claude),
                "codex" => Some(crate::app_config::AppType::Codex),
                "gemini" => Some(crate::app_config::AppType::Gemini),
                _ => None,
            }?;
            let expected =
                serde_json::from_str::<serde_json::Value>(&provider.settings_config).ok()?;
            Some(
                match crate::services::provider::read_live_settings(app_type) {
                    Ok(actual) => actual != expected,
                    Err(_) => true,
                },
            )
        })
        .any(|mismatch| mismatch)
}

fn insert_source_table_rows(
    tx: &Transaction<'_>,
    table: &str,
    rows: Vec<SourceTableRow>,
    excluded_columns: &[&str],
) -> Result<(), AppError> {
    let destination_columns = table_columns(tx, table)?;
    for row in rows {
        let selected = row
            .columns
            .iter()
            .enumerate()
            .filter(|(_, column)| {
                destination_columns.contains(*column)
                    && !excluded_columns.contains(&column.as_str())
            })
            .collect::<Vec<_>>();
        if selected.is_empty() {
            continue;
        }
        let columns = selected
            .iter()
            .map(|(_, column)| format!("\"{column}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let placeholders = (1..=selected.len())
            .map(|index| format!("?{index}"))
            .collect::<Vec<_>>()
            .join(", ");
        let values = selected
            .iter()
            .map(|(index, _)| row.values[*index].clone())
            .collect::<Vec<_>>();
        let sql = format!("INSERT OR REPLACE INTO \"{table}\" ({columns}) VALUES ({placeholders})");
        tx.execute(&sql, params_from_iter(values.iter()))
            .map_err(|error| AppError::Database(format!("Import {table} row failed: {error}")))?;
    }
    Ok(())
}

fn final_file_path(relative_path: &Path) -> Result<PathBuf, AppError> {
    if relative_path.as_os_str().is_empty()
        || relative_path.is_absolute()
        || relative_path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(AppError::InvalidInput(
            "Official migration contains an invalid final file path".to_string(),
        ));
    }

    let root = crate::config::get_app_config_dir();
    let path = root.join(relative_path);
    if fs::symlink_metadata(&path)
        .map(|metadata| metadata.file_type().is_symlink())
        .unwrap_or(false)
    {
        return Err(AppError::InvalidInput(
            "Lite migration refuses to replace a symbolic-link destination".to_string(),
        ));
    }
    Ok(path)
}

fn read_previous_final_file(path: &Path) -> Result<Option<Vec<u8>>, AppError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(AppError::io(path, error)),
    }
}

fn rollback_final_files(rollbacks: &[WrittenFileRollback]) -> Result<(), AppError> {
    let mut first_error = None;
    for rollback in rollbacks.iter().rev() {
        let result = match &rollback.previous {
            Some(bytes) => crate::config::atomic_write(&rollback.path, bytes),
            None => match fs::symlink_metadata(&rollback.path) {
                Ok(metadata) if metadata.file_type().is_symlink() => Err(AppError::InvalidInput(
                    "Lite migration rollback encountered a symbolic-link destination".to_string(),
                )),
                Ok(_) => fs::remove_file(&rollback.path)
                    .map_err(|error| AppError::io(&rollback.path, error)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(AppError::io(&rollback.path, error)),
            },
        };
        if let Err(error) = result {
            if first_error.is_none() {
                first_error = Some(error);
            }
        }
    }
    first_error.map_or(Ok(()), Err)
}

fn apply_final_files(
    artifacts: &[FinalFileArtifact],
) -> Result<Vec<WrittenFileRollback>, AppError> {
    let mut rollbacks = Vec::with_capacity(artifacts.len());
    for (index, artifact) in artifacts.iter().enumerate() {
        let path = match final_file_path(&artifact.relative_path) {
            Ok(path) => path,
            Err(error) => {
                let _ = rollback_final_files(&rollbacks);
                return Err(error);
            }
        };
        let previous = match read_previous_final_file(&path) {
            Ok(previous) => previous,
            Err(error) => {
                let _ = rollback_final_files(&rollbacks);
                return Err(error);
            }
        };
        rollbacks.push(WrittenFileRollback {
            path: path.clone(),
            previous,
        });

        if let Err(error) = crate::config::atomic_write(&path, &artifact.bytes) {
            let rollback_error = rollback_final_files(&rollbacks).err();
            return Err(rollback_error.unwrap_or(error));
        }
        if let Err(error) = inject_after_final_file_for_test(index) {
            let rollback_error = rollback_final_files(&rollbacks).err();
            return Err(rollback_error.unwrap_or(error));
        }
    }
    Ok(rollbacks)
}

fn is_migratable_setting_key(key: &str) -> bool {
    matches!(
        key,
        "global_proxy_url"
            | "rectifier_config"
            | "optimizer_config"
            | "copilot_optimizer_config"
            | "log_config"
            | "stream_check_config"
    )
}

fn import_source_tables(tx: &Transaction<'_>, tables: SourceTables) -> Result<(), AppError> {
    insert_source_table_rows(
        tx,
        "common_config_profiles",
        tables.common_config_profiles,
        &[],
    )?;
    insert_source_table_rows(tx, "mcp_servers", tables.mcp_servers, &[])?;
    insert_source_table_rows(tx, "skills", tables.skills, &[])?;
    insert_source_table_rows(tx, "skill_repos", tables.skill_repos, &[])?;
    insert_source_table_rows(tx, "model_pricing", tables.model_pricing, &[])?;
    insert_source_table_rows(
        tx,
        "proxy_config",
        tables.proxy_config,
        &["enabled", "live_takeover_active"],
    )?;
    tx.execute(
        "UPDATE proxy_config
         SET listen_port = ?1
         WHERE listen_port = 15721",
        [crate::identity::DEFAULT_PROXY_PORT],
    )
    .map_err(|error| AppError::Database(format!("Normalize proxy port failed: {error}")))?;
    tx.execute(
        "UPDATE proxy_config SET enabled = 0, live_takeover_active = 0",
        [],
    )
    .map_err(|error| AppError::Database(format!("Reset proxy runtime state failed: {error}")))?;

    for (key, value) in tables.settings {
        if !is_migratable_setting_key(&key) {
            continue;
        }
        tx.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )
        .map_err(|error| AppError::Database(format!("Import supported setting failed: {error}")))?;
    }
    Ok(())
}

fn import_snapshot(
    database: &Database,
    snapshot: SourceSnapshot,
    source: &OfficialSource,
) -> Result<(), AppError> {
    let mut conn = lock_conn!(database.conn);
    let tx = conn
        .transaction()
        .map_err(|error| AppError::Database(error.to_string()))?;
    if !destination_is_empty(&tx)? || read_setting(&tx, DECISION_KEY)?.is_some() {
        return Err(AppError::InvalidInput(
            "The Lite instance is no longer empty".to_string(),
        ));
    }

    let SourceSnapshot {
        providers,
        endpoints,
        universal_providers,
        tables,
        final_files,
        ..
    } = snapshot;
    let rollbacks = apply_final_files(&final_files)?;

    let import_result = (|| -> Result<(), AppError> {
        import_source_tables(&tx, tables)?;

        for (index, provider) in providers.into_iter().enumerate() {
            tx.execute(
                "INSERT INTO providers (
                id, app_type, name, settings_config, website_url, category,
                created_at, sort_index, notes, meta,
                common_config_profile_id, is_current, in_failover_queue
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    provider.id,
                    provider.app_type,
                    provider.name,
                    provider.settings_config,
                    provider.website_url,
                    provider.category,
                    provider.created_at,
                    provider.sort_index,
                    provider.notes,
                    provider.meta,
                    provider.common_config_profile_id,
                    provider.is_current,
                    provider.in_failover_queue,
                ],
            )
            .map_err(|error| AppError::Database(format!("Import providers row failed: {error}")))?;
            inject_after_first_provider_for_test(index)?;
        }

        for endpoint in endpoints {
            tx.execute(
                "INSERT INTO provider_endpoints (provider_id, app_type, url, added_at)
             VALUES (?1, ?2, ?3, ?4)",
                params![
                    endpoint.provider_id,
                    endpoint.app_type,
                    endpoint.url,
                    endpoint.added_at
                ],
            )
            .map_err(|error| {
                AppError::Database(format!("Import provider_endpoints row failed: {error}"))
            })?;
        }

        if let Some(universal_providers) = universal_providers {
            tx.execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES ('universal_providers', ?1)",
                [universal_providers],
            )
            .map_err(|error| {
                AppError::Database(format!("Import universal providers failed: {error}"))
            })?;
        }
        tx.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![DECISION_KEY, DECISION_MIGRATED],
        )
        .map_err(|error| {
            AppError::Database(format!("Persist migration decision failed: {error}"))
        })?;
        // Check the source while the destination transaction is still open.
        // A mutation observed here rolls back both the database and final files.
        verify_source_fingerprints(source)?;
        tx.commit().map_err(|error| {
            AppError::Database(format!("Commit official migration failed: {error}"))
        })
    })();

    if let Err(error) = import_result {
        let rollback_error = rollback_final_files(&rollbacks).err();
        return Err(rollback_error.unwrap_or(error));
    }

    let _ = crate::settings::reload_settings();
    Ok(())
}
