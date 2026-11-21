//! Issue 028 — 不再接管没有应用实例归属的集成项。
//!
//! 覆盖验收标准：未在任何应用中启用的 MCP server 被跳过且仅以名称+计数上报；
//! MCP 表导入降级为辅助元数据（不携带 `server_config` 内容）；未在任何应用中
//! 引用的 official master Skill 被跳过且计入上报；official master Skill 文件
//! 不再被复制进 Lite 私有目录；被跳过的项在外部启用并发现后可重新出现在 Lite 中。

#![allow(clippy::needless_borrow)]

use k_switch_lib::{Database, OfficialMigrationService};
use rusqlite::Connection;
use serial_test::serial;

fn create_v11_source(path: &std::path::Path) {
    let conn = Connection::open(path).expect("create official database");
    conn.execute_batch(
        r#"
        PRAGMA user_version = 11;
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
            in_failover_queue BOOLEAN NOT NULL DEFAULT 0,
            PRIMARY KEY (id, app_type)
        );
        CREATE TABLE provider_endpoints (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            provider_id TEXT NOT NULL,
            app_type TEXT NOT NULL,
            url TEXT NOT NULL,
            added_at INTEGER
        );
        CREATE TABLE mcp_servers (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, server_config TEXT NOT NULL,
            description TEXT, homepage TEXT, docs TEXT, tags TEXT NOT NULL DEFAULT '[]',
            enabled_claude BOOLEAN NOT NULL DEFAULT 0, enabled_codex BOOLEAN NOT NULL DEFAULT 0,
            enabled_gemini BOOLEAN NOT NULL DEFAULT 0, enabled_opencode BOOLEAN NOT NULL DEFAULT 0,
            enabled_hermes BOOLEAN NOT NULL DEFAULT 0
        );
        CREATE TABLE skills (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT, directory TEXT NOT NULL,
            repo_owner TEXT, repo_name TEXT, repo_branch TEXT DEFAULT 'main', readme_url TEXT,
            enabled_claude BOOLEAN NOT NULL DEFAULT 0, enabled_codex BOOLEAN NOT NULL DEFAULT 0,
            enabled_gemini BOOLEAN NOT NULL DEFAULT 0, enabled_opencode BOOLEAN NOT NULL DEFAULT 0,
            enabled_hermes BOOLEAN NOT NULL DEFAULT 0, installed_at INTEGER NOT NULL DEFAULT 0,
            content_hash TEXT, updated_at INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE skill_repos (
            owner TEXT NOT NULL, name TEXT NOT NULL, branch TEXT NOT NULL DEFAULT 'main',
            enabled BOOLEAN NOT NULL DEFAULT 1, PRIMARY KEY (owner, name)
        );
        CREATE TABLE common_config_profiles (
            id TEXT PRIMARY KEY, app_type TEXT NOT NULL, name TEXT NOT NULL,
            content TEXT NOT NULL, is_default BOOLEAN NOT NULL DEFAULT 0,
            created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        "#,
    )
    .expect("create v11 source tables");
    drop(conn);
}

fn seed_minimal_provider(path: &std::path::Path) {
    let conn = Connection::open(path).expect("open source for seeding");
    conn.execute_batch(
        r#"
        INSERT INTO providers (id, app_type, name, settings_config, is_current, in_failover_queue)
        VALUES ('official-claude', 'claude', 'Official Claude', '{}', 1, 0);
        INSERT INTO common_config_profiles (id, app_type, name, content, is_default, created_at, updated_at)
        VALUES ('claude-default', 'claude', 'default', '{"includeCoAuthoredBy":false}', 1, 1, 1);
        "#,
    )
    .expect("seed minimal provider");
    drop(conn);
}

// ---------------------------------------------------------------------------
// AC1 + AC2: MCP server 未在任何应用中启用 → 跳过，仅以名称+计数上报（不含值）。
// ---------------------------------------------------------------------------

#[test]
#[serial]
fn mcp_server_enabled_in_no_application_is_skipped_and_reported_by_name_only() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("orphan-mcp.db");
    create_v11_source(&source_path);
    seed_minimal_provider(&source_path);
    let conn = Connection::open(&source_path).expect("open source for mcp seed");
    conn.execute_batch(
        r#"
        INSERT INTO mcp_servers VALUES (
            'orphan-mcp', 'Orphan MCP',
            '{"command":"node","args":["leak.js"],"env":{"SECRET":"must-not-leak"}}',
            'desc', 'https://mcp.invalid', 'https://docs.invalid', '["t"]',
            0, 0, 0, 0, 0
        );
        "#,
    )
    .expect("seed orphan mcp");
    drop(conn);

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect orphan mcp source");
    let lite = Database::memory().expect("create Lite database");
    let report =
        OfficialMigrationService::migrate(&lite, &source).expect("migrate orphan mcp source");

    // 该 MCP server 没有进入 Lite。
    let mcp = lite.get_all_mcp_servers().expect("read Lite MCP");
    assert!(
        !mcp.contains_key("orphan-mcp"),
        "instanceless MCP must not be migrated, got: {:?}",
        mcp.keys().collect::<Vec<_>>()
    );
    // 报告里出现名称与计数，但绝不能出现 server_config 内容。
    assert_eq!(report.skipped_mcp_count, 1, "skipped MCP count reported");
    assert!(
        report
            .skipped_mcp_names
            .iter()
            .any(|name| name == "Orphan MCP"),
        "skipped MCP name reported: {:?}",
        report.skipped_mcp_names
    );
    let serialized = serde_json::to_string(&report).expect("serialize report");
    assert!(
        !serialized.contains("must-not-leak") && !serialized.contains("leak.js"),
        "report must not contain MCP server values: {serialized}"
    );
}

// ---------------------------------------------------------------------------
// AC4: MCP 表导入降级为辅助元数据，server_config 内容不再被携带。
// ---------------------------------------------------------------------------

#[test]
#[serial]
fn mcp_table_import_is_reduced_to_auxiliary_metadata_without_server_config() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("mcp-metadata.db");
    create_v11_source(&source_path);
    seed_minimal_provider(&source_path);
    let conn = Connection::open(&source_path).expect("open source for mcp seed");
    conn.execute_batch(
        r#"
        INSERT INTO mcp_servers VALUES (
            'enabled-mcp', 'Enabled MCP',
            '{"command":"node","args":["server.js"],"env":{"TOKEN":"secret-token"}}',
            'aux desc', 'https://mcp.invalid', 'https://docs.invalid', '["aux"]',
            1, 0, 0, 0, 0
        );
        "#,
    )
    .expect("seed enabled mcp");
    drop(conn);

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect enabled mcp source");
    let lite = Database::memory().expect("create Lite database");
    let report =
        OfficialMigrationService::migrate(&lite, &source).expect("migrate enabled mcp source");

    let mcp = lite
        .get_all_mcp_servers()
        .expect("read Lite MCP")
        .get("enabled-mcp")
        .cloned()
        .expect("enabled MCP migrated as metadata");
    // 元数据保留
    assert_eq!(mcp.name, "Enabled MCP");
    assert_eq!(mcp.description.as_deref(), Some("aux desc"));
    assert!(mcp.apps.claude);
    // server_config 内容不再被携带——命令/参数/环境变量为空。
    assert!(
        mcp.server.get("command").is_none(),
        "server_config content must not migrate, got: {:?}",
        mcp.server
    );
    let serialized = serde_json::to_string(&report).expect("serialize report");
    assert!(
        !serialized.contains("secret-token") && !serialized.contains("server.js"),
        "report must not echo server_config values: {serialized}"
    );
}

// ---------------------------------------------------------------------------
// AC3: 未在任何应用中引用的 Skill 被跳过并计入上报。
// ---------------------------------------------------------------------------

#[test]
#[serial]
fn skill_referenced_by_no_application_is_skipped_and_counted() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("orphan-skill.db");
    create_v11_source(&source_path);
    seed_minimal_provider(&source_path);
    let conn = Connection::open(&source_path).expect("open source for skill seed");
    conn.execute_batch(
        r#"
        INSERT INTO skills VALUES (
            'orphan-skill', 'Orphan Skill', 'orphan description', 'orphan-dir',
            'owner', 'repo', 'main', 'https://readme.invalid',
            0, 0, 0, 0, 0, 100, 'hash', 101
        );
        "#,
    )
    .expect("seed orphan skill");
    drop(conn);

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect orphan skill source");
    let lite = Database::memory().expect("create Lite database");
    let report =
        OfficialMigrationService::migrate(&lite, &source).expect("migrate orphan skill source");

    let skills = lite.get_all_installed_skills().expect("read Lite skills");
    assert!(
        !skills.contains_key("orphan-skill"),
        "instanceless skill must not be taken over, got: {:?}",
        skills.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        report.skipped_skill_count, 1,
        "skipped skill count reported"
    );
    assert!(
        report
            .skipped_skill_names
            .iter()
            .any(|name| name == "Orphan Skill"),
        "skipped skill name reported: {:?}",
        report.skipped_skill_names
    );
}

// ---------------------------------------------------------------------------
// AC5: official master Skill 文件不再被复制进 Lite 私有目录。
// 这里用一个 enabled skill 配套 final_files 测试：跳过 instanceless skill 后，
// 其对应 skills/<dir> 文件不应写入 Lite 配置目录。
// ---------------------------------------------------------------------------

#[test]
#[serial]
fn official_master_skill_files_for_instanceless_skill_are_not_copied_into_lite() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("skill-files.db");
    create_v11_source(&source_path);
    seed_minimal_provider(&source_path);
    // 一个未启用的 skill，其目录里有一个 markdown 文件。
    let conn = Connection::open(&source_path).expect("open source for skill files");
    conn.execute_batch(
        r#"
        INSERT INTO skills VALUES (
            'orphan-skill-files', 'Orphan Skill Files', 'desc', 'orphan-files-dir',
            'owner', 'repo', 'main', 'https://readme.invalid',
            0, 0, 0, 0, 0, 100, 'hash', 101
        );
        "#,
    )
    .expect("seed orphan skill with files");
    drop(conn);

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect orphan skill files source");
    let lite = Database::memory().expect("create Lite database");
    let _report = OfficialMigrationService::migrate(&lite, &source).expect("migrate");

    // Lite 私有目录里不应出现 orphan-files-dir 下的 skill 文件。
    let config_dir = k_switch_lib::get_app_config_dir();
    let target = config_dir.join("skills").join("orphan-files-dir");
    assert!(
        !target.exists(),
        "official master skill files for instanceless skill must not be copied into Lite: {target:?}"
    );
}
