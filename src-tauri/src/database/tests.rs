//! 数据库模块测试
//!
//! 包含 Schema 迁移和基本功能的测试。

use super::*;
use crate::app_config::MultiAppConfig;
use crate::prompt::Prompt;
use crate::provider::{Provider, ProviderManager};
use crate::services::stream_check::StreamCheckConfig;
use indexmap::IndexMap;
use rusqlite::{params, Connection};
use serde_json::json;
use std::collections::HashMap;

#[test]
fn stream_check_default_does_not_rewrite_an_explicit_codex_target() {
    let db = Database::memory().expect("memory database");
    let explicit = StreamCheckConfig {
        codex_model: "gpt-5.4@medium".to_string(),
        ..StreamCheckConfig::default()
    };

    db.save_stream_check_config(&explicit)
        .expect("save explicit stream-check config");

    assert_eq!(
        db.get_stream_check_config()
            .expect("load explicit stream-check config")
            .codex_model,
        "gpt-5.4@medium"
    );
}

#[test]
fn legacy_json_migration_preserves_existing_prompt_rows_without_importing_profiles() {
    let mut config = MultiAppConfig::default();
    config.prompts.claude.prompts.insert(
        "legacy".to_string(),
        Prompt {
            id: "legacy".to_string(),
            name: "Legacy profile".to_string(),
            content: "must not migrate".to_string(),
            description: None,
            enabled: true,
            created_at: None,
            updated_at: None,
        },
    );
    let db = Database::memory().expect("memory database");
    {
        let conn = db.conn.lock().expect("database lock");
        conn.execute(
            "INSERT INTO prompts (id, app_type, name, content, enabled) VALUES (?1, ?2, ?3, ?4, ?5)",
            params!["existing", "claude", "Existing", "keep me", true],
        )
        .expect("insert existing prompt row");
    }

    db.migrate_from_json(&config)
        .expect("migrate legacy config");

    let conn = db.conn.lock().expect("database lock");
    let rows = conn
        .prepare("SELECT id, content FROM prompts WHERE app_type = ?1 ORDER BY id")
        .expect("prepare prompt query")
        .query_map(params!["claude"], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .expect("query prompt rows")
        .collect::<Result<Vec<_>, _>>()
        .expect("collect prompt rows");
    assert_eq!(rows, vec![("existing".to_string(), "keep me".to_string())]);
}
use tempfile::NamedTempFile;

const LEGACY_SCHEMA_SQL: &str = r#"
    CREATE TABLE providers (
        id TEXT NOT NULL,
        app_type TEXT NOT NULL,
        name TEXT NOT NULL,
        settings_config TEXT NOT NULL,
        PRIMARY KEY (id, app_type)
    );
    CREATE TABLE provider_endpoints (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        provider_id TEXT NOT NULL,
        app_type TEXT NOT NULL,
        url TEXT NOT NULL
    );
    CREATE TABLE mcp_servers (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        server_config TEXT NOT NULL
    );
    CREATE TABLE prompts (
        id TEXT NOT NULL,
        app_type TEXT NOT NULL,
        name TEXT NOT NULL,
        content TEXT NOT NULL,
        PRIMARY KEY (id, app_type)
    );
    CREATE TABLE skills (
        key TEXT PRIMARY KEY,
        installed BOOLEAN NOT NULL DEFAULT 0
    );
    CREATE TABLE skill_repos (
        owner TEXT NOT NULL,
        name TEXT NOT NULL,
        PRIMARY KEY (owner, name)
    );
    CREATE TABLE settings (
        key TEXT PRIMARY KEY,
        value TEXT
    );
"#;

// v3.8.x（schema v1）的真实表结构快照：用于验证从 v3.8.* 升级到当前版本的迁移链路
// 参考：tag v3.8.3 的 src-tauri/src/database/schema.rs
const V3_8_SCHEMA_V1_SQL: &str = r#"
    CREATE TABLE providers (
        id TEXT NOT NULL,
        app_type TEXT NOT NULL,
        name TEXT NOT NULL,
        settings_config TEXT NOT NULL,
        website_url TEXT,
        category TEXT,
        created_at INTEGER,
        sort_index INTEGER,
        notes TEXT,
        icon TEXT,
        icon_color TEXT,
        meta TEXT NOT NULL DEFAULT '{}',
        is_current BOOLEAN NOT NULL DEFAULT 0,
        PRIMARY KEY (id, app_type)
    );
    CREATE TABLE provider_endpoints (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        provider_id TEXT NOT NULL,
        app_type TEXT NOT NULL,
        url TEXT NOT NULL,
        added_at INTEGER,
        FOREIGN KEY (provider_id, app_type) REFERENCES providers(id, app_type) ON DELETE CASCADE
    );
    CREATE TABLE mcp_servers (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        server_config TEXT NOT NULL,
        description TEXT,
        homepage TEXT,
        docs TEXT,
        tags TEXT NOT NULL DEFAULT '[]',
        enabled_claude BOOLEAN NOT NULL DEFAULT 0,
        enabled_codex BOOLEAN NOT NULL DEFAULT 0,
        enabled_gemini BOOLEAN NOT NULL DEFAULT 0
    );
    CREATE TABLE prompts (
        id TEXT NOT NULL,
        app_type TEXT NOT NULL,
        name TEXT NOT NULL,
        content TEXT NOT NULL,
        description TEXT,
        enabled BOOLEAN NOT NULL DEFAULT 1,
        created_at INTEGER,
        updated_at INTEGER,
        PRIMARY KEY (id, app_type)
    );
    CREATE TABLE skills (
        key TEXT PRIMARY KEY,
        installed BOOLEAN NOT NULL DEFAULT 0,
        installed_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE skill_repos (
        owner TEXT NOT NULL,
        name TEXT NOT NULL,
        branch TEXT NOT NULL DEFAULT 'main',
        enabled BOOLEAN NOT NULL DEFAULT 1,
        PRIMARY KEY (owner, name)
    );
    CREATE TABLE settings (
        key TEXT PRIMARY KEY,
        value TEXT
    );
"#;

#[derive(Debug)]
struct ColumnInfo {
    r#type: String,
    notnull: i64,
    default: Option<String>,
}

fn get_column_info(conn: &Connection, table: &str, column: &str) -> ColumnInfo {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info(\"{table}\");"))
        .expect("prepare pragma");
    let mut rows = stmt.query([]).expect("query pragma");
    while let Some(row) = rows.next().expect("read row") {
        let column_name: String = row.get(1).expect("name");
        if column_name.eq_ignore_ascii_case(column) {
            return ColumnInfo {
                r#type: row.get::<_, String>(2).expect("type"),
                notnull: row.get::<_, i64>(3).expect("notnull"),
                default: row.get::<_, Option<String>>(4).ok().flatten(),
            };
        }
    }
    panic!("column {table}.{column} not found");
}

fn normalize_default(default: &Option<String>) -> Option<String> {
    default
        .as_ref()
        .map(|s| s.trim_matches('\'').trim_matches('"').to_string())
}

#[test]
fn schema_migration_sets_user_version_when_missing() {
    let conn = Connection::open_in_memory().expect("open memory db");

    Database::create_tables_on_conn(&conn).expect("create tables");
    assert_eq!(
        Database::get_user_version(&conn).expect("read version before"),
        0
    );

    Database::apply_schema_migrations_on_conn(&conn).expect("apply migration");

    assert_eq!(
        Database::get_user_version(&conn).expect("read version after"),
        SCHEMA_VERSION
    );
}

#[test]
fn schema_migration_rejects_future_version() {
    let conn = Connection::open_in_memory().expect("open memory db");
    Database::create_tables_on_conn(&conn).expect("create tables");
    Database::set_user_version(&conn, SCHEMA_VERSION + 1).expect("set future version");

    let err =
        Database::apply_schema_migrations_on_conn(&conn).expect_err("should reject higher version");
    assert!(
        err.to_string().contains("数据库版本过新"),
        "unexpected error: {err}"
    );
}

#[test]
fn schema_migration_v10_adds_common_config_profiles_and_provider_reference() {
    let conn = Connection::open_in_memory().expect("open memory db");
    Database::create_tables_on_conn(&conn).expect("create v10 tables");
    conn.execute(
        "INSERT INTO providers (id, app_type, name, settings_config)
         VALUES ('existing', 'claude', 'Existing', '{}')",
        [],
    )
    .expect("seed existing provider");
    Database::set_user_version(&conn, 10).expect("mark schema v10");

    Database::apply_schema_migrations_on_conn(&conn).expect("migrate v10 to current");

    assert!(
        Database::has_column(&conn, "providers", "common_config_profile_id")
            .expect("check provider profile reference")
    );
    let existing_reference: Option<String> = conn
        .query_row(
            "SELECT common_config_profile_id FROM providers
             WHERE id = 'existing' AND app_type = 'claude'",
            [],
            |row| row.get(0),
        )
        .expect("read migrated provider reference");
    assert_eq!(existing_reference, None);
    let default_content: String = conn
        .query_row(
            "SELECT content FROM common_config_profiles
             WHERE id = 'claude-default' AND app_type = 'claude'",
            [],
            |row| row.get(0),
        )
        .expect("read migrated Claude default profile");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&default_content)
            .expect("default profile contains valid JSON"),
        json!({ "includeCoAuthoredBy": false })
    );
    let codex_default: String = conn
        .query_row(
            "SELECT content FROM common_config_profiles
             WHERE id = 'codex-default' AND app_type = 'codex'",
            [],
            |row| row.get(0),
        )
        .expect("read migrated Codex default profile");
    assert!(codex_default.trim().is_empty());
    let gemini_default: String = conn
        .query_row(
            "SELECT content FROM common_config_profiles
             WHERE id = 'gemini-default' AND app_type = 'gemini'",
            [],
            |row| row.get(0),
        )
        .expect("read migrated Gemini default profile");
    assert_eq!(gemini_default, "{}");
}

#[test]
fn schema_migration_v11_to_v12_keeps_default_profiles_intact() {
    let conn = Connection::open_in_memory().expect("open memory db");
    Database::create_tables_on_conn(&conn).expect("create v11 tables");
    // seed default profiles manually to simulate v11 state
    Database::seed_default_common_config_profiles(&conn).expect("seed v11 default profiles");
    Database::set_user_version(&conn, 11).expect("mark schema v11");

    Database::apply_schema_migrations_on_conn(&conn).expect("migrate v11 to v12");

    assert_eq!(
        Database::get_user_version(&conn).expect("read version"),
        SCHEMA_VERSION
    );
    // default profile rows仍然存在且内容为 seed 值（运行时分层迁移才负责填入真实内容）
    let claude_default_content: String = conn
        .query_row(
            "SELECT content FROM common_config_profiles
             WHERE id = 'claude-default' AND app_type = 'claude'",
            [],
            |row| row.get(0),
        )
        .expect("read claude default");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&claude_default_content).expect("valid JSON"),
        json!({ "includeCoAuthoredBy": false })
    );
}

#[test]
fn schema_migration_v12_to_v13_adds_kind_and_provider_profile_column() {
    let conn = Connection::open_in_memory().expect("open memory db");
    Database::create_tables_on_conn(&conn).expect("create v12 tables");
    Database::seed_default_common_config_profiles(&conn).expect("seed v12 defaults");
    Database::set_user_version(&conn, 12).expect("mark schema v12");

    Database::apply_schema_migrations_on_conn(&conn).expect("migrate v12 to v13");

    assert_eq!(
        Database::get_user_version(&conn).expect("read version"),
        SCHEMA_VERSION
    );

    // kind 列存在且存量 default 为 global
    let kind: String = conn
        .query_row(
            "SELECT kind FROM common_config_profiles WHERE id = 'codex-default'",
            [],
            |row| row.get(0),
        )
        .expect("read codex default kind");
    assert_eq!(kind, "global");

    // 服务商 default 种子已插入
    let provider_default: (String, String) = conn
        .query_row(
            "SELECT kind, content FROM common_config_profiles WHERE id = 'codex-provider-default'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read codex provider default");
    assert_eq!(provider_default.0, "provider");
    assert_eq!(provider_default.1, "");

    // providers 表有 provider_common_config_profile_id 列
    let has_col: bool = conn
        .prepare("SELECT provider_common_config_profile_id FROM providers LIMIT 0")
        .is_ok();
    assert!(
        has_col,
        "providers should have provider_common_config_profile_id column"
    );
}

#[test]
fn startup_on_a_genuine_v12_database_succeeds() {
    // 真实 v12 形态：表无 kind 列、旧 UNIQUE(app_type,name)、旧默认索引。
    // 回归目标：048 初版曾在此形态上启动崩溃（种子 INSERT 引用不存在的 kind 列）。
    let conn = Connection::open_in_memory().expect("open memory db");
    conn.execute_batch(
        "CREATE TABLE common_config_profiles (
            id TEXT PRIMARY KEY,
            app_type TEXT NOT NULL CHECK (app_type IN ('claude', 'codex', 'gemini')),
            name TEXT NOT NULL COLLATE NOCASE,
            content TEXT NOT NULL,
            is_default BOOLEAN NOT NULL DEFAULT 0,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            UNIQUE (app_type, name)
        );
        CREATE UNIQUE INDEX idx_common_config_profiles_default
            ON common_config_profiles(app_type) WHERE is_default = 1;
        INSERT INTO common_config_profiles
            (id, app_type, name, content, is_default, created_at, updated_at)
        VALUES
            ('claude-default', 'claude', 'default', '{\"includeCoAuthoredBy\":false}', 1, 0, 0),
            ('codex-default', 'codex', 'default', '', 1, 0, 0),
            ('gemini-default', 'gemini', 'default', '{}', 1, 0, 0);",
    )
    .expect("build genuine v12 common_config_profiles table");
    Database::set_user_version(&conn, 12).expect("mark schema v12");

    // 真实启动顺序：先 create_tables（含种子），再迁移。两步都不得报错。
    Database::create_tables_on_conn(&conn).expect("startup create_tables on v12 db");
    Database::apply_schema_migrations_on_conn(&conn).expect("migrate v12 to v13");

    assert_eq!(
        Database::get_user_version(&conn).expect("read version"),
        SCHEMA_VERSION
    );

    // kind 列存在，三条存量 default 归 global
    for id in ["claude-default", "codex-default", "gemini-default"] {
        let kind: String = conn
            .query_row(
                "SELECT kind FROM common_config_profiles WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .expect("read kind");
        assert_eq!(kind, "global", "{id} should stay global");
    }

    // 服务商 default 种子已就位
    let provider_default: (String, String) = conn
        .query_row(
            "SELECT kind, content FROM common_config_profiles WHERE id = 'codex-provider-default'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read codex provider default");
    assert_eq!(provider_default.0, "provider");
    assert_eq!(provider_default.1, "");

    // providers 表有 provider_common_config_profile_id 列
    let has_col: bool = conn
        .prepare("SELECT provider_common_config_profile_id FROM providers LIMIT 0")
        .is_ok();
    assert!(
        has_col,
        "providers should have provider_common_config_profile_id column"
    );
}

#[test]
fn schema_migration_adds_missing_columns_for_providers() {
    let conn = Connection::open_in_memory().expect("open memory db");

    // 创建旧版 providers 表，缺少新增列
    conn.execute_batch(LEGACY_SCHEMA_SQL)
        .expect("seed old schema");

    Database::apply_schema_migrations_on_conn(&conn).expect("apply migrations");

    // 验证关键新增列已补齐
    for (table, column) in [
        ("providers", "meta"),
        ("providers", "is_current"),
        ("provider_endpoints", "added_at"),
        ("mcp_servers", "enabled_gemini"),
        ("prompts", "updated_at"),
        ("skills", "installed_at"),
        ("skill_repos", "enabled"),
    ] {
        assert!(
            Database::has_column(&conn, table, column).expect("check column"),
            "{table}.{column} should exist after migration"
        );
    }

    // 验证 meta 列约束保持一致
    let meta = get_column_info(&conn, "providers", "meta");
    assert_eq!(meta.notnull, 1, "meta should be NOT NULL");
    assert_eq!(
        normalize_default(&meta.default).as_deref(),
        Some("{}"),
        "meta default should be '{{}}'"
    );

    assert_eq!(
        Database::get_user_version(&conn).expect("version after migration"),
        SCHEMA_VERSION
    );
}

#[test]
fn schema_migration_aligns_column_defaults_and_types() {
    let conn = Connection::open_in_memory().expect("open memory db");
    conn.execute_batch(LEGACY_SCHEMA_SQL)
        .expect("seed old schema");

    Database::apply_schema_migrations_on_conn(&conn).expect("apply migrations");

    let is_current = get_column_info(&conn, "providers", "is_current");
    assert_eq!(is_current.r#type, "BOOLEAN");
    assert_eq!(is_current.notnull, 1);
    assert_eq!(normalize_default(&is_current.default).as_deref(), Some("0"));

    let tags = get_column_info(&conn, "mcp_servers", "tags");
    assert_eq!(tags.r#type, "TEXT");
    assert_eq!(tags.notnull, 1);
    assert_eq!(normalize_default(&tags.default).as_deref(), Some("[]"));

    let enabled = get_column_info(&conn, "prompts", "enabled");
    assert_eq!(enabled.r#type, "BOOLEAN");
    assert_eq!(enabled.notnull, 1);
    assert_eq!(normalize_default(&enabled.default).as_deref(), Some("1"));

    let installed_at = get_column_info(&conn, "skills", "installed_at");
    assert_eq!(installed_at.r#type, "INTEGER");
    assert_eq!(installed_at.notnull, 1);
    assert_eq!(
        normalize_default(&installed_at.default).as_deref(),
        Some("0")
    );

    let branch = get_column_info(&conn, "skill_repos", "branch");
    assert_eq!(branch.r#type, "TEXT");
    assert_eq!(normalize_default(&branch.default).as_deref(), Some("main"));

    let skill_repo_enabled = get_column_info(&conn, "skill_repos", "enabled");
    assert_eq!(skill_repo_enabled.r#type, "BOOLEAN");
    assert_eq!(skill_repo_enabled.notnull, 1);
    assert_eq!(
        normalize_default(&skill_repo_enabled.default).as_deref(),
        Some("1")
    );
}

#[test]
fn schema_create_tables_include_pricing_model_columns() {
    let conn = Connection::open_in_memory().expect("open memory db");
    Database::create_tables_on_conn(&conn).expect("create tables");

    let multiplier = get_column_info(&conn, "proxy_config", "default_cost_multiplier");
    assert_eq!(multiplier.r#type, "TEXT");
    assert_eq!(multiplier.notnull, 1);
    assert_eq!(normalize_default(&multiplier.default).as_deref(), Some("1"));

    let pricing_source = get_column_info(&conn, "proxy_config", "pricing_model_source");
    assert_eq!(pricing_source.r#type, "TEXT");
    assert_eq!(pricing_source.notnull, 1);
    assert_eq!(
        normalize_default(&pricing_source.default).as_deref(),
        Some("response")
    );
}

#[test]
fn schema_migration_v4_adds_pricing_model_columns() {
    let conn = Connection::open_in_memory().expect("open memory db");
    conn.execute_batch(
        r#"
        CREATE TABLE providers (
            id TEXT NOT NULL,
            app_type TEXT NOT NULL,
            name TEXT NOT NULL,
            settings_config TEXT NOT NULL DEFAULT '{}',
            meta TEXT NOT NULL DEFAULT '{}',
            PRIMARY KEY (id, app_type)
        );
        CREATE TABLE proxy_config (app_type TEXT PRIMARY KEY);
        CREATE TABLE proxy_request_logs (request_id TEXT PRIMARY KEY, model TEXT NOT NULL);
        CREATE TABLE mcp_servers (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            server_config TEXT NOT NULL,
            enabled_claude INTEGER NOT NULL DEFAULT 0,
            enabled_codex INTEGER NOT NULL DEFAULT 0,
            enabled_gemini INTEGER NOT NULL DEFAULT 0,
            enabled_opencode INTEGER NOT NULL DEFAULT 0
        );
        "#,
    )
    .expect("seed v4 schema");

    Database::set_user_version(&conn, 4).expect("set user_version=4");
    Database::apply_schema_migrations_on_conn(&conn).expect("apply migrations");

    let multiplier = get_column_info(&conn, "proxy_config", "default_cost_multiplier");
    assert_eq!(multiplier.r#type, "TEXT");
    assert_eq!(multiplier.notnull, 1);
    assert_eq!(normalize_default(&multiplier.default).as_deref(), Some("1"));

    let pricing_source = get_column_info(&conn, "proxy_config", "pricing_model_source");
    assert_eq!(pricing_source.r#type, "TEXT");
    assert_eq!(pricing_source.notnull, 1);
    assert_eq!(
        normalize_default(&pricing_source.default).as_deref(),
        Some("response")
    );

    assert_eq!(
        Database::get_user_version(&conn).expect("version after migration"),
        SCHEMA_VERSION
    );
}

#[test]
fn schema_create_tables_repairs_legacy_proxy_config_singleton_to_per_app() {
    let conn = Connection::open_in_memory().expect("open memory db");

    // 模拟测试版 v2：user_version=2，但 proxy_config 仍是单例结构（无 app_type）
    Database::set_user_version(&conn, 2).expect("set user_version");
    conn.execute_batch(
        r#"
        CREATE TABLE proxy_config (
            id INTEGER PRIMARY KEY,
            enabled INTEGER NOT NULL DEFAULT 0,
            listen_address TEXT NOT NULL DEFAULT '127.0.0.1',
            listen_port INTEGER NOT NULL DEFAULT 5000,
            max_retries INTEGER NOT NULL DEFAULT 3,
            request_timeout INTEGER NOT NULL DEFAULT 300,
            enable_logging INTEGER NOT NULL DEFAULT 1,
            target_app TEXT NOT NULL DEFAULT 'claude',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        INSERT INTO proxy_config (id, enabled) VALUES (1, 1);
        "#,
    )
    .expect("seed legacy proxy_config");

    Database::create_tables_on_conn(&conn).expect("create tables should repair proxy_config");

    assert!(
        Database::has_column(&conn, "proxy_config", "app_type").expect("check app_type"),
        "proxy_config should be migrated to per-app structure"
    );

    let count: i32 = conn
        .query_row("SELECT COUNT(*) FROM proxy_config", [], |r| r.get(0))
        .expect("count rows");
    assert_eq!(count, 3, "per-app proxy_config should have 3 rows");

    // 新结构下应能按 app_type 查询
    let _: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM proxy_config WHERE app_type = 'claude'",
            [],
            |r| r.get(0),
        )
        .expect("query by app_type");
}

#[test]
fn migration_from_v3_8_schema_v1_to_current_schema_v3() {
    let conn = Connection::open_in_memory().expect("open memory db");
    conn.execute("PRAGMA foreign_keys = ON;", [])
        .expect("enable foreign keys");

    // 模拟 v3.8.* 用户的数据库（schema v1）
    conn.execute_batch(V3_8_SCHEMA_V1_SQL)
        .expect("seed v3.8 schema v1");
    Database::set_user_version(&conn, 1).expect("set user_version=1");

    // 插入一条旧版 Provider + Skill（用于验证迁移不会破坏既有数据）
    conn.execute(
        "INSERT INTO providers (
            id, app_type, name, settings_config, website_url, category,
            created_at, sort_index, notes, icon, icon_color, meta, is_current
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            "p1",
            "claude",
            "Test Provider",
            serde_json::to_string(&json!({ "anthropicApiKey": "sk-test" })).unwrap(),
            Option::<String>::None,
            Option::<String>::None,
            Option::<i64>::None,
            Option::<usize>::None,
            Option::<String>::None,
            Option::<String>::None,
            Option::<String>::None,
            "{}",
            1,
        ],
    )
    .expect("seed provider");

    conn.execute(
        "INSERT INTO skills (key, installed, installed_at) VALUES (?1, ?2, ?3)",
        params!["claude:demo-skill", 1, 1700000000i64],
    )
    .expect("seed legacy skill");

    // 按应用启动流程：先 create_tables（补齐新增表），再 apply_schema_migrations（按 user_version 迁移）
    Database::create_tables_on_conn(&conn).expect("create tables");
    Database::apply_schema_migrations_on_conn(&conn).expect("apply migrations");

    assert_eq!(
        Database::get_user_version(&conn).expect("user_version after migration"),
        SCHEMA_VERSION
    );

    // v1 -> v2：providers 新增字段必须补齐
    for column in [
        "cost_multiplier",
        "limit_daily_usd",
        "limit_monthly_usd",
        "provider_type",
        "in_failover_queue",
    ] {
        assert!(
            Database::has_column(&conn, "providers", column).expect("check column"),
            "providers.{column} should exist after migration"
        );
    }

    // 旧 provider 不应丢失，且新增字段应有默认值
    let provider_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM providers WHERE id = 'p1' AND app_type = 'claude'",
            [],
            |r| r.get(0),
        )
        .expect("count providers");
    assert_eq!(provider_count, 1);

    let cost_multiplier: String = conn
        .query_row(
            "SELECT cost_multiplier FROM providers WHERE id = 'p1' AND app_type = 'claude'",
            [],
            |r| r.get(0),
        )
        .expect("read cost_multiplier");
    assert_eq!(cost_multiplier, "1.0");

    // v2 -> v3：skills 表重建为统一结构，并设置 pending 标记（后续由启动时扫描文件系统重建数据）
    assert!(
        Database::has_column(&conn, "skills", "enabled_claude").expect("check skills v3 column"),
        "skills table should be migrated to v3 structure"
    );
    let skills_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM skills", [], |r| r.get(0))
        .expect("count skills");
    assert_eq!(skills_count, 0, "skills table should be rebuilt empty");

    let pending: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'skills_ssot_migration_pending'",
            [],
            |r| r.get(0),
        )
        .ok();
    assert!(
        matches!(pending.as_deref(), Some("true") | Some("1")),
        "skills_ssot_migration_pending should be set after v2->v3 migration"
    );
    let snapshot: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'skills_ssot_migration_snapshot'",
            [],
            |r| r.get(0),
        )
        .ok();
    let snapshot = snapshot.expect("skills migration snapshot should be recorded");
    let snapshot_rows: serde_json::Value =
        serde_json::from_str(&snapshot).expect("parse skills migration snapshot");
    assert!(
        snapshot_rows
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| {
                row.get("directory").and_then(|v| v.as_str()) == Some("demo-skill")
                    && row.get("app_type").and_then(|v| v.as_str()) == Some("claude")
            })),
        "skills migration snapshot should preserve legacy app mapping"
    );

    // v3.9+ 新增：proxy_config 三行 seed 必须存在（否则 UI 会查不到默认值）
    let proxy_rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM proxy_config", [], |r| r.get(0))
        .expect("count proxy_config rows");
    assert_eq!(proxy_rows, 3);

    // token 使用统计表已移除（ADR 0009，v14 DROP）
    let pricing_table: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='model_pricing'",
            [],
            |r| r.get(0),
        )
        .expect("check model_pricing existence");
    assert_eq!(pricing_table, 0, "model_pricing must be dropped");
}

#[test]
fn schema_dry_run_does_not_write_to_disk() {
    // Create minimal valid config for migration
    let mut apps = HashMap::new();
    apps.insert("claude".to_string(), ProviderManager::default());

    let config = MultiAppConfig {
        version: 2,
        apps,
        mcp: Default::default(),
        prompts: Default::default(),
        skills: Default::default(),
        common_config_snippets: Default::default(),
        claude_common_config_snippet: None,
    };

    // Dry-run should succeed without any file I/O errors
    let result = Database::migrate_from_json_dry_run(&config);
    assert!(
        result.is_ok(),
        "Dry-run should succeed with valid config: {result:?}"
    );
}

#[test]
fn dry_run_validates_schema_compatibility() {
    // Create config with actual provider data
    let mut providers = IndexMap::new();
    providers.insert(
        "test-provider".to_string(),
        Provider {
            id: "test-provider".to_string(),
            name: "Test Provider".to_string(),
            settings_config: json!({
                "anthropicApiKey": "sk-test-123",
            }),
            website_url: None,
            category: None,
            created_at: Some(1234567890),
            sort_index: None,
            notes: None,
            meta: None,
            in_failover_queue: false,
        },
    );

    let manager = ProviderManager {
        providers,
        current: "test-provider".to_string(),
    };

    let mut apps = HashMap::new();
    apps.insert("claude".to_string(), manager);

    let config = MultiAppConfig {
        version: 2,
        apps,
        mcp: Default::default(),
        prompts: Default::default(),
        skills: Default::default(),
        common_config_snippets: Default::default(),
        claude_common_config_snippet: None,
    };

    // Dry-run should validate the full migration path
    let result = Database::migrate_from_json_dry_run(&config);
    assert!(
        result.is_ok(),
        "Dry-run should succeed with provider data: {result:?}"
    );
}

#[test]
fn ensure_incremental_auto_vacuum_rebuilds_existing_file_db() {
    let temp = NamedTempFile::new().expect("create temp db file");
    let path = temp.path().to_path_buf();

    let conn = Connection::open(&path).expect("open temp db");
    conn.execute("PRAGMA auto_vacuum = NONE;", [])
        .expect("set none auto_vacuum");
    Database::create_tables_on_conn(&conn).expect("create tables");

    assert_eq!(
        Database::get_auto_vacuum_mode(&conn).expect("auto_vacuum before rebuild"),
        0,
        "existing file db should start with NONE auto_vacuum"
    );

    let rebuilt =
        Database::ensure_incremental_auto_vacuum_on_conn(&conn).expect("enable incremental mode");
    assert!(rebuilt, "existing db should require rebuild via VACUUM");
    drop(conn);

    let reopened = Connection::open(&path).expect("reopen temp db");
    assert_eq!(
        Database::get_auto_vacuum_mode(&reopened).expect("auto_vacuum after rebuild"),
        2,
        "file db should persist INCREMENTAL auto_vacuum after VACUUM rebuild"
    );
}

#[test]
fn schema_migration_v14_to_v15_drops_provider_icon_columns() {
    let conn = Connection::open_in_memory().expect("open memory db");
    Database::create_tables_on_conn(&conn).expect("create tables");
    // 模拟 v14 时代的表形状（098 前带 icon 列）；当前 create_tables 已含时跳过
    if !Database::has_column(&conn, "providers", "icon").expect("check icon") {
        conn.execute("ALTER TABLE providers ADD COLUMN icon TEXT", [])
            .expect("add legacy icon column");
    }
    if !Database::has_column(&conn, "providers", "icon_color").expect("check icon_color") {
        conn.execute("ALTER TABLE providers ADD COLUMN icon_color TEXT", [])
            .expect("add legacy icon_color column");
    }
    conn.execute(
        "INSERT INTO providers (id, app_type, name, settings_config, icon, icon_color, meta)
         VALUES ('p1', 'claude', 'Anthropic 官方', '{}', 'anthropic', '#D4915D', '{\"x\":1}')",
        [],
    )
    .expect("seed provider with legacy icon");
    Database::set_user_version(&conn, 14).expect("mark schema v14");

    Database::apply_schema_migrations_on_conn(&conn).expect("migrate v14 to current");

    assert!(
        !Database::has_column(&conn, "providers", "icon").expect("check icon"),
        "providers.icon 应在 v15 移除"
    );
    assert!(
        !Database::has_column(&conn, "providers", "icon_color").expect("check icon_color"),
        "providers.icon_color 应在 v15 移除"
    );
    let (name, meta): (String, String) = conn
        .query_row(
            "SELECT name, meta FROM providers WHERE id = 'p1' AND app_type = 'claude'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("read migrated provider");
    assert_eq!(name, "Anthropic 官方");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&meta).expect("meta json"),
        json!({"x":1})
    );
}

#[test]
fn schema_migration_v15_to_v16_strips_billing_meta_keys() {
    let conn = Connection::open_in_memory().expect("open memory db");
    Database::create_tables_on_conn(&conn).expect("create tables");
    conn.execute(
        "INSERT INTO providers (id, app_type, name, settings_config, meta)
         VALUES ('p1', 'claude', 'A', '{}', '{\"costMultiplier\":\"1.5\",\"pricingModelSource\":\"response\",\"notes\":\"keep\"}')",
        [],
    )
    .expect("seed provider with billing meta");
    conn.execute(
        "INSERT INTO providers (id, app_type, name, settings_config, meta)
         VALUES ('p2', 'codex', 'B', '{}', '{\"websiteUrl\":\"x\"}')",
        [],
    )
    .expect("seed provider without billing meta");
    Database::set_user_version(&conn, 15).expect("mark schema v15");

    Database::apply_schema_migrations_on_conn(&conn).expect("migrate v15 to current");

    let meta1: String = conn
        .query_row("SELECT meta FROM providers WHERE id = 'p1'", [], |row| {
            row.get(0)
        })
        .expect("read p1 meta");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&meta1).expect("meta json"),
        json!({"notes":"keep"})
    );
    let meta2: String = conn
        .query_row("SELECT meta FROM providers WHERE id = 'p2'", [], |row| {
            row.get(0)
        })
        .expect("read p2 meta");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&meta2).expect("meta json"),
        json!({"websiteUrl":"x"})
    );
    assert_eq!(
        Database::get_user_version(&conn).expect("read version"),
        SCHEMA_VERSION
    );
}
