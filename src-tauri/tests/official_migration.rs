#[cfg(feature = "test-hooks")]
use k_switch_lib::{configure_official_migration_fault_for_test, OfficialMigrationFault};
use k_switch_lib::{
    get_claude_settings_path, get_codex_config_path, AppState, AppType, Database,
    MigrationGateStatus, OfficialMigrationService, OfficialSourceSupport, ProviderService,
};
use rusqlite::{params, Connection};
use serde_json::json;
use serial_test::serial;
use std::sync::Arc;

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
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT);
        "#,
    )
    .expect("create official schema");

    conn.execute(
        "INSERT INTO providers (
            id, app_type, name, settings_config, website_url, category,
            created_at, sort_index, notes, icon, icon_color, meta,
            is_current, in_failover_queue
         ) VALUES (?1, 'claude', ?2, ?3, ?4, 'custom', 100, 7, ?5, 'spark', '#123456', ?6, 1, 1)",
        params![
            "official-claude",
            "Official Claude Source",
            json!({
                "env": {
                    "ANTHROPIC_AUTH_TOKEN": "SENTINEL_CLAUDE_KEY",
                    "ANTHROPIC_BASE_URL": "https://source.invalid"
                }
            })
            .to_string(),
            "https://provider.invalid",
            "preserved note",
            json!({"testConfig": {"testModel": "glm-source-model"}}).to_string(),
        ],
    )
    .expect("insert provider");
    conn.execute(
        "INSERT INTO provider_endpoints (provider_id, app_type, url, added_at)
         VALUES ('official-claude', 'claude', 'https://endpoint.invalid', 101)",
        [],
    )
    .expect("insert endpoint");

    let universal = json!({
        "universal-source": {
            "id": "universal-source",
            "name": "Universal Source",
            "providerType": "custom",
            "apps": {"claude": true, "codex": false, "gemini": false},
            "baseUrl": "https://universal.invalid",
            "apiKey": "SENTINEL_UNIVERSAL_KEY",
            "models": {},
            "notes": "universal note",
            "sortIndex": 3
        }
    });
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('universal_providers', ?1)",
        [universal.to_string()],
    )
    .expect("insert universal providers");
}

fn create_versioned_source(path: &std::path::Path, version: i32, provider_id: &str) {
    let conn = Connection::open(path).expect("create versioned official database");
    conn.execute_batch(&format!(
        r#"
        PRAGMA user_version = {version};
        CREATE TABLE providers (
            id TEXT NOT NULL,
            app_type TEXT NOT NULL,
            name TEXT NOT NULL,
            settings_config TEXT NOT NULL,
            is_current BOOLEAN NOT NULL DEFAULT 0,
            PRIMARY KEY (id, app_type)
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT);
        "#
    ))
    .expect("create versioned schema");
    conn.execute(
        "INSERT INTO providers (id, app_type, name, settings_config, is_current)
         VALUES (?1, 'claude', 'Versioned', ?2, 1)",
        params![
            provider_id,
            json!({"env": {"ANTHROPIC_AUTH_TOKEN": "VERSIONED_SENTINEL"}}).to_string()
        ],
    )
    .expect("insert versioned provider");
}

#[test]
#[serial]
fn current_official_source_requires_decision_and_migrates_private_state_only() {
    let temp = tempfile::tempdir().expect("temp directory");
    std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());

    let source_path = temp.path().join("official.db");
    create_v11_source(&source_path);
    let harness_path = get_claude_settings_path();
    std::fs::create_dir_all(harness_path.parent().expect("harness parent"))
        .expect("create harness directory");
    let harness_before = br#"{"env":{"ANTHROPIC_AUTH_TOKEN":"HARNESS_SENTINEL"}}"#;
    std::fs::write(&harness_path, harness_before).expect("seed harness file");

    let lite = Database::memory().expect("create Lite database");
    let preflight = OfficialMigrationService::preflight(&lite).expect("preflight empty Lite");
    assert_eq!(preflight.status, MigrationGateStatus::DiscoveryRequired);
    assert!(preflight.sources.is_empty());
    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect official source");
    let gate =
        OfficialMigrationService::probe(&lite, vec![source.clone()]).expect("probe migration gate");

    assert_eq!(gate.status, MigrationGateStatus::DecisionRequired);
    assert_eq!(gate.sources.len(), 1);
    assert_eq!(gate.sources[0].schema_version, Some(11));

    let report =
        OfficialMigrationService::migrate(&lite, &source).expect("migrate official source");
    assert_eq!(report.providers_imported, 1);
    assert_eq!(report.universal_providers_imported, 1);
    assert!(
        report.current_selection_mismatch,
        "the imported current selection differs from the Harness file"
    );

    let provider = lite
        .get_provider_by_id("official-claude", "claude")
        .expect("read migrated provider")
        .expect("migrated provider exists");
    assert_eq!(provider.sort_index, Some(7));
    assert_eq!(provider.notes.as_deref(), Some("preserved note"));
    assert!(provider.in_failover_queue);
    assert_eq!(
        provider
            .meta
            .as_ref()
            .and_then(|meta| meta.test_config.as_ref())
            .and_then(|config| config.test_model.as_deref()),
        Some("glm-source-model")
    );
    assert_eq!(
        lite.get_current_provider("claude")
            .expect("read current provider")
            .as_deref(),
        Some("official-claude")
    );
    assert!(lite
        .get_all_universal_providers()
        .expect("read universal providers")
        .contains_key("universal-source"));
    assert_eq!(
        std::fs::read(&harness_path).expect("read harness after migration"),
        harness_before
    );

    let after =
        OfficialMigrationService::probe(&lite, vec![source]).expect("probe completed migration");
    assert_eq!(after.status, MigrationGateStatus::Completed);
    assert_eq!(
        OfficialMigrationService::preflight(&lite)
            .expect("preflight completed migration")
            .status,
        MigrationGateStatus::Completed
    );
    assert_eq!(
        lite.get_all_providers("claude")
            .expect("list migrated providers")
            .len(),
        1,
        "reopening after success must not duplicate providers"
    );

    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[test]
#[serial]
fn empty_lite_ignores_generated_defaults_but_rejects_user_settings() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("official.db");
    create_v11_source(&source_path);
    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect official source");
    let lite = Database::memory().expect("create Lite database");

    lite.init_default_official_providers()
        .expect("seed official providers");
    lite.init_default_skill_repos()
        .expect("seed default skill repositories");
    let generated_only = OfficialMigrationService::probe(&lite, vec![source.clone()])
        .expect("probe generated defaults");
    assert_eq!(
        generated_only.status,
        MigrationGateStatus::DecisionRequired,
        "generated defaults must not make the Lite instance non-empty"
    );

    lite.set_global_proxy_url(Some("http://127.0.0.1:1080"))
        .expect("save user setting");
    assert_eq!(
        OfficialMigrationService::preflight(&lite)
            .expect("preflight user setting")
            .status,
        MigrationGateStatus::NotRequired
    );
    let with_user_setting =
        OfficialMigrationService::probe(&lite, vec![source]).expect("probe user setting");
    assert_eq!(with_user_setting.status, MigrationGateStatus::NotRequired);
}

#[cfg(feature = "test-hooks")]
#[test]
#[serial]
fn failed_destination_transaction_remains_empty_and_retryable() {
    let temp = tempfile::tempdir().expect("temp directory");
    std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());
    let source_dir = temp.path().join("official");
    std::fs::create_dir_all(&source_dir).expect("create official directory");
    let source_path = source_dir.join("official.db");
    create_v11_source(&source_path);
    std::fs::write(
        source_dir.join("settings.json"),
        serde_json::to_vec_pretty(&k_switch_lib::AppSettings::default())
            .expect("serialize official settings"),
    )
    .expect("write official settings");
    std::fs::write(
        source_dir.join("codex_oauth_auth.json"),
        serde_json::to_vec_pretty(&json!({
            "version": 1,
            "accounts": {
                "transaction-account": {
                    "refresh_token": "TRANSACTION_OAUTH_SECRET_SENTINEL"
                }
            },
            "default_account_id": "transaction-account"
        }))
        .expect("serialize official OAuth store"),
    )
    .expect("write official OAuth store");
    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect official source");
    let lite = Database::memory().expect("create Lite database");

    configure_official_migration_fault_for_test(Some(OfficialMigrationFault::AfterFirstProvider));
    let failure = OfficialMigrationService::migrate(&lite, &source)
        .expect_err("injected migration should fail");
    assert!(failure.to_string().contains("injected migration failure"));
    assert!(lite
        .get_provider_by_id("official-claude", "claude")
        .expect("read rolled back provider")
        .is_none());
    assert_eq!(
        OfficialMigrationService::probe(&lite, vec![source.clone()])
            .expect("probe after failure")
            .status,
        MigrationGateStatus::DecisionRequired
    );
    let lite_dir = temp.path().join(".k-switch");
    let files_after_failure = std::fs::read_dir(&lite_dir)
        .map(|entries| {
            entries
                .map(|entry| entry.expect("read Lite entry").path())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert!(files_after_failure.is_empty());

    configure_official_migration_fault_for_test(None);
    let report =
        OfficialMigrationService::migrate(&lite, &source).expect("retry migration after rollback");
    assert_eq!(report.providers_imported, 1);
    let final_files = std::fs::read_dir(&lite_dir)
        .expect("read Lite directory after retry")
        .map(|entry| {
            entry
                .expect("read Lite final entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(
        final_files,
        std::collections::HashSet::from([
            "settings.json".to_string(),
            "codex_oauth_auth.json".to_string()
        ])
    );
    assert!(final_files.iter().all(|name| !name.contains(".tmp.")));
    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[cfg(feature = "test-hooks")]
#[test]
#[serial]
fn failed_final_file_import_restores_lite_files_and_database() {
    let temp = tempfile::tempdir().expect("temp directory");
    std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());

    let source_dir = temp.path().join("official");
    std::fs::create_dir_all(&source_dir).expect("create official source directory");
    let source_path = source_dir.join("cc-switch.db");
    create_v11_source(&source_path);
    std::fs::write(
        source_dir.join("settings.json"),
        serde_json::to_vec_pretty(&k_switch_lib::AppSettings::default())
            .expect("serialize official settings"),
    )
    .expect("write official settings");
    let source_oauth = serde_json::to_vec_pretty(&json!({
        "version": 1,
        "accounts": {
            "file-rollback-account": {
                "refresh_token": "FINAL_FILE_OAUTH_SECRET_SENTINEL"
            }
        },
        "default_account_id": "file-rollback-account"
    }))
    .expect("serialize official OAuth store");
    std::fs::write(source_dir.join("codex_oauth_auth.json"), &source_oauth)
        .expect("write official OAuth store");

    let lite_dir = temp.path().join(".k-switch");
    std::fs::create_dir_all(&lite_dir).expect("create Lite directory");
    let lite_settings = lite_dir.join("settings.json");
    let previous = b"LITE_SETTINGS_BEFORE_MIGRATION";
    std::fs::write(&lite_settings, previous).expect("seed existing Lite settings");

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect official source");
    let lite = Database::memory().expect("create Lite database");
    configure_official_migration_fault_for_test(Some(OfficialMigrationFault::AfterFirstFinalFile));

    OfficialMigrationService::migrate(&lite, &source)
        .expect_err("injected final-file failure must abort migration");

    assert_eq!(
        std::fs::read(&lite_settings).expect("read restored Lite settings"),
        previous
    );
    assert!(!lite_dir.join("codex_oauth_auth.json").exists());
    let lite_entries = std::fs::read_dir(&lite_dir)
        .expect("read restored Lite directory")
        .map(|entry| {
            entry
                .expect("read restored Lite entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect::<Vec<_>>();
    assert_eq!(lite_entries, vec!["settings.json"]);
    assert!(lite_entries.iter().all(|name| !name.contains(".tmp.")));
    assert_eq!(
        std::fs::read(source_dir.join("codex_oauth_auth.json"))
            .expect("reread official OAuth store"),
        source_oauth
    );
    assert!(lite
        .get_provider_by_id("official-claude", "claude")
        .expect("read rolled back provider")
        .is_none());
    assert!(lite
        .get_setting("official_migration_decision_v1")
        .expect("read migration decision")
        .is_none());

    configure_official_migration_fault_for_test(None);
    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[test]
#[serial]
fn discovery_reads_the_official_default_directory_and_no_source_is_quiet() {
    let temp = tempfile::tempdir().expect("temp directory");
    std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());
    let official_dir = temp.path().join(".cc-switch");
    std::fs::create_dir_all(&official_dir).expect("create official directory");
    let official_db = official_dir.join("cc-switch.db");
    create_v11_source(&official_db);

    let lite = Database::memory().expect("create Lite database");
    let discovered =
        OfficialMigrationService::discover_official_sources().expect("discover official source");
    assert_eq!(discovered.len(), 1);
    assert_eq!(discovered[0].schema_version, Some(11));
    assert_eq!(
        OfficialMigrationService::probe(&lite, discovered)
            .expect("probe discovered source")
            .status,
        MigrationGateStatus::DecisionRequired
    );

    std::fs::remove_file(&official_db).expect("remove official database");
    assert!(OfficialMigrationService::discover_official_sources()
        .expect("discover empty home")
        .is_empty());
    assert_eq!(
        OfficialMigrationService::probe(&lite, Vec::new())
            .expect("probe without source")
            .status,
        MigrationGateStatus::NotRequired
    );
    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[test]
#[serial]
fn fresh_start_is_persisted_and_cannot_be_replaced_by_later_import() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("official.db");
    create_v11_source(&source_path);
    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect official source");
    let lite = Database::memory().expect("create Lite database");

    let pending = OfficialMigrationService::probe(&lite, vec![source.clone()])
        .expect("probe pending migration");
    assert!(!pending.allows_destination_initialization());

    OfficialMigrationService::choose_fresh_start(&lite).expect("choose fresh start");
    let fresh =
        OfficialMigrationService::probe(&lite, vec![source.clone()]).expect("probe fresh start");
    assert_eq!(fresh.status, MigrationGateStatus::FreshStart);
    assert!(fresh.allows_destination_initialization());
    assert!(OfficialMigrationService::migrate(&lite, &source).is_err());
    assert!(lite
        .get_provider_by_id("official-claude", "claude")
        .expect("read provider after fresh start")
        .is_none());
}

#[test]
fn sqlite_v1_through_v11_use_supported_logical_adapters() {
    for version in 1..=11 {
        let temp = tempfile::tempdir().expect("temp directory");
        let source_path = temp.path().join(format!("official-v{version}.db"));
        let provider_id = format!("provider-v{version}");
        create_versioned_source(&source_path, version, &provider_id);

        let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
            .expect("inspect supported schema");
        assert_eq!(source.schema_version, Some(version));
        assert_eq!(source.support_state, OfficialSourceSupport::Supported);

        let lite = Database::memory().expect("create Lite database");
        OfficialMigrationService::migrate(&lite, &source).expect("migrate supported schema");
        assert!(lite
            .get_provider_by_id(&provider_id, "claude")
            .expect("read migrated provider")
            .is_some());
    }
}

#[test]
fn sqlite_v1_singleton_proxy_policy_is_normalized_without_takeover_state() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("official-v1-proxy.db");
    let conn = Connection::open(&source_path).expect("create v1 official database");
    conn.execute_batch(
        r#"
        PRAGMA user_version = 1;
        CREATE TABLE providers (
            id TEXT NOT NULL,
            app_type TEXT NOT NULL,
            name TEXT NOT NULL,
            settings_config TEXT NOT NULL,
            is_current BOOLEAN NOT NULL DEFAULT 0,
            PRIMARY KEY (id, app_type)
        );
        INSERT INTO providers VALUES (
            'v1-provider', 'claude', 'V1 Provider',
            '{"env":{"ANTHROPIC_AUTH_TOKEN":"V1_PROXY_SENTINEL"}}', 1
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT);
        INSERT INTO settings VALUES ('proxy_takeover_claude', 'true');
        INSERT INTO settings VALUES ('auto_failover_enabled_codex', 'true');
        CREATE TABLE proxy_config (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            proxy_enabled INTEGER NOT NULL DEFAULT 0,
            listen_address TEXT NOT NULL DEFAULT '127.0.0.1',
            listen_port INTEGER NOT NULL DEFAULT 15721,
            max_retries INTEGER NOT NULL DEFAULT 3,
            enable_logging INTEGER NOT NULL DEFAULT 1,
            streaming_first_byte_timeout INTEGER NOT NULL DEFAULT 60,
            streaming_idle_timeout INTEGER NOT NULL DEFAULT 120,
            non_streaming_timeout INTEGER NOT NULL DEFAULT 600
        );
        INSERT INTO proxy_config VALUES (1, 1, '127.0.0.2', 16666, 7, 0, 31, 61, 301);
        CREATE TABLE circuit_breaker_config (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            failure_threshold INTEGER NOT NULL,
            success_threshold INTEGER NOT NULL,
            timeout_seconds INTEGER NOT NULL,
            error_rate_threshold REAL NOT NULL,
            min_requests INTEGER NOT NULL
        );
        INSERT INTO circuit_breaker_config VALUES (1, 11, 5, 121, 0.75, 17);
        "#,
    )
    .expect("create real v1 proxy schema");
    drop(conn);

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect v1 official source");
    let lite = Database::memory().expect("create Lite database");
    OfficialMigrationService::migrate(&lite, &source).expect("migrate v1 proxy policy");

    let runtime = tokio::runtime::Runtime::new().expect("create runtime");
    let global = runtime
        .block_on(lite.get_global_proxy_config())
        .expect("read global proxy policy");
    assert!(global.proxy_enabled);
    assert_eq!(global.listen_address, "127.0.0.2");
    assert_eq!(global.listen_port, 16666);
    assert!(!global.enable_logging);

    for app_type in ["claude", "codex", "gemini"] {
        let policy = runtime
            .block_on(lite.get_proxy_config_for_app(app_type))
            .expect("read per-app proxy policy");
        assert!(
            !policy.enabled,
            "migration must reset takeover for {app_type}"
        );
        assert_eq!(policy.max_retries, 7);
        assert_eq!(policy.streaming_first_byte_timeout, 31);
        assert_eq!(policy.streaming_idle_timeout, 61);
        assert_eq!(policy.non_streaming_timeout, 301);
        assert_eq!(policy.circuit_failure_threshold, 11);
        assert_eq!(policy.circuit_success_threshold, 5);
        assert_eq!(policy.circuit_timeout_seconds, 121);
        assert_eq!(policy.circuit_error_rate_threshold, 0.75);
        assert_eq!(policy.circuit_min_requests, 17);
        assert_eq!(policy.auto_failover_enabled, app_type == "codex");
    }
}

#[test]
fn sqlite_v2_legacy_skills_are_normalized_into_unified_rows() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("official-v2-skills.db");
    let conn = Connection::open(&source_path).expect("create official source");
    conn.execute_batch(
        r#"
        PRAGMA user_version = 2;
        CREATE TABLE providers (
            id TEXT NOT NULL,
            app_type TEXT NOT NULL,
            name TEXT NOT NULL,
            settings_config TEXT NOT NULL,
            is_current BOOLEAN NOT NULL DEFAULT 0,
            PRIMARY KEY (id, app_type)
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT);
        CREATE TABLE skills (
            directory TEXT NOT NULL,
            app_type TEXT NOT NULL,
            installed BOOLEAN NOT NULL DEFAULT 0,
            installed_at INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (directory, app_type)
        );
        INSERT INTO skills (directory, app_type, installed, installed_at)
        VALUES ('legacy-codex-skill', 'codex', 1, 1700000000),
               ('not-installed', 'claude', 0, 1700000001);
        "#,
    )
    .expect("create v2 legacy skills");
    drop(conn);

    let source =
        OfficialMigrationService::inspect_sqlite_source(&source_path).expect("inspect v2 source");
    let lite = Database::memory().expect("create Lite database");
    OfficialMigrationService::migrate(&lite, &source).expect("migrate v2 skills");

    let skills = lite
        .get_all_installed_skills()
        .expect("read normalized skills");
    let skill = skills
        .values()
        .find(|skill| skill.directory == "legacy-codex-skill")
        .expect("installed legacy skill");
    assert_eq!(skill.id, "local:legacy-codex-skill");
    assert!(skill.apps.codex);
    assert!(!skill.apps.claude);
    assert_eq!(skill.installed_at, 1_700_000_000);
    assert!(!skills
        .values()
        .any(|skill| skill.directory == "not-installed"));
}

#[test]
fn sqlite_v1_prefixed_skill_keys_merge_application_flags() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("official-v1-skills.db");
    let conn = Connection::open(&source_path).expect("create official source");
    conn.execute_batch(
        r#"
        PRAGMA user_version = 1;
        CREATE TABLE providers (
            id TEXT NOT NULL,
            app_type TEXT NOT NULL,
            name TEXT NOT NULL,
            settings_config TEXT NOT NULL,
            is_current BOOLEAN NOT NULL DEFAULT 0,
            PRIMARY KEY (id, app_type)
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT);
        CREATE TABLE skills (
            key TEXT PRIMARY KEY,
            installed BOOLEAN NOT NULL DEFAULT 0,
            installed_at INTEGER NOT NULL DEFAULT 0
        );
        INSERT INTO skills (key, installed, installed_at)
        VALUES ('claude:shared-skill', 1, 1700000000),
               ('codex:shared-skill', 1, 1700000010);
        "#,
    )
    .expect("create v1 legacy skills");
    drop(conn);

    let source =
        OfficialMigrationService::inspect_sqlite_source(&source_path).expect("inspect v1 source");
    let lite = Database::memory().expect("create Lite database");
    OfficialMigrationService::migrate(&lite, &source).expect("migrate v1 skills");

    let skills = lite
        .get_all_installed_skills()
        .expect("read normalized skills");
    let skill = skills
        .get("local:shared-skill")
        .expect("merged legacy skill");
    assert!(skill.apps.claude);
    assert!(skill.apps.codex);
    assert_eq!(skill.installed_at, 1_700_000_000);
}

#[test]
fn codex_credentials_normalize_without_converting_oauth_material() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("config.json");
    std::fs::write(
        &source_path,
        serde_json::to_vec_pretty(&json!({
            "codex": {
                "current": "auth-key",
                "providers": {
                    "auth-key": {
                        "id": "auth-key",
                        "name": "Auth key",
                        "settingsConfig": {
                            "auth": {"OPENAI_API_KEY": "PRIMARY_KEY"},
                            "config": r#"model_provider = "glm"
[model_providers.glm]
experimental_bearer_token = "IGNORED_BEARER"
"#
                        }
                    },
                    "bearer": {
                        "id": "bearer",
                        "name": "Bearer",
                        "settingsConfig": {
                            "auth": {},
                            "config": r#"model_provider = "glm"
[model_providers.glm]
experimental_bearer_token = "THIRD_PARTY_BEARER"
"#
                        }
                    },
                    "oauth": {
                        "id": "oauth",
                        "name": "OAuth",
                        "settingsConfig": {
                            "auth": {"auth_mode": "chatgpt", "access_token": "OAUTH_SENTINEL"},
                            "config": r#"model_provider = "glm"
[model_providers.glm]
experimental_bearer_token = "OAUTH_BEARER"
"#
                        }
                    },
                    "missing": {
                        "id": "missing",
                        "name": "Missing",
                        "settingsConfig": {
                            "auth": {},
                            "config": r#"model_provider = "glm"
[model_providers.glm]
"#
                        }
                    }
                }
            }
        }))
        .expect("serialize codex source"),
    )
    .expect("write codex source");

    let source = OfficialMigrationService::inspect_legacy_json_source(&source_path)
        .expect("inspect codex source");
    let lite = Database::memory().expect("create Lite database");
    let report = OfficialMigrationService::migrate(&lite, &source).expect("migrate codex source");

    let auth_key = lite
        .get_provider_by_id("auth-key", "codex")
        .expect("read auth-key provider")
        .expect("auth-key provider exists");
    assert_eq!(
        auth_key.settings_config["auth"]["OPENAI_API_KEY"],
        "PRIMARY_KEY"
    );

    let bearer = lite
        .get_provider_by_id("bearer", "codex")
        .expect("read bearer provider")
        .expect("bearer provider exists");
    assert_eq!(
        bearer.settings_config["auth"]["OPENAI_API_KEY"],
        "THIRD_PARTY_BEARER"
    );
    assert!(!bearer.settings_config["config"]
        .to_string()
        .contains("THIRD_PARTY_BEARER"));

    let oauth = lite
        .get_provider_by_id("oauth", "codex")
        .expect("read oauth provider")
        .expect("oauth provider exists");
    assert!(oauth.settings_config["auth"]
        .get("OPENAI_API_KEY")
        .is_none());
    assert_eq!(
        oauth.settings_config["auth"]["access_token"],
        "OAUTH_SENTINEL"
    );

    let missing = lite
        .get_provider_by_id("missing", "codex")
        .expect("read missing provider")
        .expect("missing provider exists");
    assert_eq!(
        missing.meta.as_ref().and_then(|meta| meta.needs_credential),
        Some(true)
    );
    assert_eq!(report.needs_credential_count, 1);
    assert!(!serde_json::to_string(&report)
        .expect("serialize report")
        .contains("PRIMARY_KEY"));
}

#[test]
#[serial]
fn codex_legacy_common_config_merges_sparse_model_provider_fields() {
    let temp = tempfile::tempdir().expect("temp directory");
    std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());
    let source_path = temp.path().join("codex-common-config.db");
    create_v11_source(&source_path);
    let conn = Connection::open(&source_path).expect("open official source");
    conn.execute("DELETE FROM provider_endpoints", [])
        .expect("clear fixture endpoints");
    conn.execute("DELETE FROM providers", [])
        .expect("clear fixture providers");
    conn.execute("DELETE FROM settings", [])
        .expect("clear fixture settings");

    let provider_config = r#"model_provider = "custom"
model = "provider-model"

[model_providers.custom]
name = "custom"
base_url = "https://provider.invalid/v1"
wire_api = "responses"
requires_openai_auth = true
request_max_retries = 1
"#;
    conn.execute(
        "INSERT INTO providers (
            id, app_type, name, settings_config, meta, is_current, in_failover_queue
         ) VALUES ('codex-sparse-common', 'codex', 'Codex Sparse Common', ?1, ?2, 1, 0)",
        params![
            json!({
                "auth": {"OPENAI_API_KEY": "SYNTHETIC_MIGRATION_KEY"},
                "config": provider_config
            })
            .to_string(),
            json!({"commonConfigEnabled": true}).to_string(),
        ],
    )
    .expect("insert Codex provider");
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('common_config_codex', ?1)",
        [r#"model_provider = "custom"
model = "profile-model"

[model_providers.custom]
request_max_retries = 9
stream_max_retries = 4
"#],
    )
    .expect("insert Codex legacy common config");
    drop(conn);

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect common-config source");
    let state = AppState::new(Arc::new(Database::memory().expect("create Lite database")));
    OfficialMigrationService::migrate(state.db.as_ref(), &source)
        .expect("migrate Codex common config");

    let provider = state
        .db
        .get_provider_by_id("codex-sparse-common", "codex")
        .expect("read migrated provider")
        .expect("migrated provider exists");
    let config = provider.settings_config["config"]
        .as_str()
        .expect("Codex config string")
        .parse::<toml::Value>()
        .expect("parse migrated Codex config");
    let custom = config["model_providers"]["custom"]
        .as_table()
        .expect("custom model provider table");

    assert_eq!(
        custom.get("name").and_then(toml::Value::as_str),
        Some("custom")
    );
    assert_eq!(
        custom.get("base_url").and_then(toml::Value::as_str),
        Some("https://provider.invalid/v1")
    );
    assert_eq!(
        custom.get("wire_api").and_then(toml::Value::as_str),
        Some("responses")
    );
    assert_eq!(
        custom
            .get("request_max_retries")
            .and_then(toml::Value::as_integer),
        Some(9)
    );
    assert_eq!(
        custom
            .get("stream_max_retries")
            .and_then(toml::Value::as_integer),
        Some(4)
    );

    ProviderService::switch(&state, AppType::Codex, "codex-sparse-common")
        .expect("switch migrated Codex provider");
    let live_config = std::fs::read_to_string(get_codex_config_path())
        .expect("read effective Codex config")
        .parse::<toml::Value>()
        .expect("parse effective Codex config");
    let live_custom = live_config["model_providers"]["custom"]
        .as_table()
        .expect("effective custom model provider table");

    assert_eq!(
        live_config.get("model").and_then(toml::Value::as_str),
        Some("profile-model")
    );
    assert_eq!(
        live_custom.get("base_url").and_then(toml::Value::as_str),
        Some("https://provider.invalid/v1")
    );
    assert_eq!(
        live_custom.get("wire_api").and_then(toml::Value::as_str),
        Some("responses")
    );
    assert_eq!(
        live_custom
            .get("request_max_retries")
            .and_then(toml::Value::as_integer),
        Some(9)
    );
}

#[test]
fn legacy_common_config_preserves_references_and_materializes_only_owned_forbidden_fields() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("legacy-common-config.db");
    create_v11_source(&source_path);
    let conn = Connection::open(&source_path).expect("open official source");
    conn.execute("DELETE FROM provider_endpoints", [])
        .expect("clear fixture endpoints");
    conn.execute("DELETE FROM providers", [])
        .expect("clear fixture providers");
    conn.execute("DELETE FROM settings", [])
        .expect("clear fixture settings");

    let shared_claude = json!({
        "includeCoAuthoredBy": true,
        "env": {
            "SHARED_FLAG": "shared",
            "ANTHROPIC_AUTH_TOKEN": "OWNED_PROFILE_SECRET_SENTINEL",
            "ANTHROPIC_BASE_URL": "https://owned-profile.invalid"
        }
    });
    let enabled_settings = json!({
        "includeCoAuthoredBy": true,
        "env": {
            "SHARED_FLAG": "shared",
            "ANTHROPIC_AUTH_TOKEN": "OWNED_PROFILE_SECRET_SENTINEL",
            "ANTHROPIC_BASE_URL": "https://owned-profile.invalid",
            "PROVIDER_ONLY": "keep"
        }
    });
    let disabled_settings = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "DISABLED_PROVIDER_SECRET_SENTINEL",
            "PROVIDER_ONLY": "detached"
        }
    });
    for (id, name, settings, meta) in [
        (
            "common-enabled",
            "Common Enabled",
            enabled_settings,
            json!({"commonConfigEnabled": true}),
        ),
        (
            "common-disabled",
            "Common Disabled",
            disabled_settings,
            json!({"commonConfigEnabled": false}),
        ),
    ] {
        conn.execute(
            "INSERT INTO providers (
                id, app_type, name, settings_config, meta, is_current, in_failover_queue
             ) VALUES (?1, 'claude', ?2, ?3, ?4, 0, 0)",
            params![id, name, settings.to_string(), meta.to_string()],
        )
        .expect("insert common-config provider");
    }
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('common_config_claude', ?1)",
        [shared_claude.to_string()],
    )
    .expect("insert Claude legacy common config");
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('common_config_gemini', ?1)",
        [json!({
            "SAFE_FLAG": "safe",
            "GEMINI_API_KEY": "UNOWNED_PROFILE_SECRET_SENTINEL"
        })
        .to_string()],
    )
    .expect("insert unowned Gemini legacy common config");
    drop(conn);

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect common-config source");
    let lite = Database::memory().expect("create Lite database");
    let report =
        OfficialMigrationService::migrate(&lite, &source).expect("migrate legacy common configs");

    let claude_profile = lite
        .get_common_config_profile("claude", "claude-default")
        .expect("read Claude default profile")
        .expect("Claude default profile exists");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&claude_profile.content)
            .expect("parse Claude default profile"),
        json!({
            "includeCoAuthoredBy": true,
            "env": {"SHARED_FLAG": "shared"}
        })
    );

    let enabled = lite
        .get_provider_by_id("common-enabled", "claude")
        .expect("read enabled provider")
        .expect("enabled provider exists");
    let enabled_meta = enabled.meta.as_ref().expect("enabled provider metadata");
    assert_eq!(
        enabled_meta.common_config_profile_id.as_deref(),
        Some("claude-default")
    );
    assert_eq!(enabled_meta.common_config_enabled, Some(true));
    assert!(enabled.settings_config.get("includeCoAuthoredBy").is_none());
    assert!(enabled.settings_config["env"].get("SHARED_FLAG").is_none());
    assert_eq!(
        enabled.settings_config["env"]["ANTHROPIC_AUTH_TOKEN"],
        "OWNED_PROFILE_SECRET_SENTINEL"
    );
    assert_eq!(enabled.settings_config["env"]["PROVIDER_ONLY"], "keep");

    let disabled = lite
        .get_provider_by_id("common-disabled", "claude")
        .expect("read disabled provider")
        .expect("disabled provider exists");
    let disabled_meta = disabled.meta.as_ref().expect("disabled provider metadata");
    assert!(disabled_meta.common_config_profile_id.is_none());
    assert_eq!(disabled_meta.common_config_enabled, Some(false));
    assert_eq!(
        disabled.settings_config["env"]["ANTHROPIC_AUTH_TOKEN"],
        "DISABLED_PROVIDER_SECRET_SENTINEL"
    );

    let gemini_profile = lite
        .get_common_config_profile("gemini", "gemini-default")
        .expect("read Gemini default profile")
        .expect("Gemini default profile exists");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&gemini_profile.content)
            .expect("parse Gemini default profile"),
        json!({"SAFE_FLAG": "safe"})
    );
    assert!(report
        .omitted_field_paths
        .contains(&"common_config_gemini.GEMINI_API_KEY".to_string()));
    let safe_report = serde_json::to_string(&report).expect("serialize migration report");
    assert!(!safe_report.contains("OWNED_PROFILE_SECRET_SENTINEL"));
    assert!(!safe_report.contains("UNOWNED_PROFILE_SECRET_SENTINEL"));
    assert!(!claude_profile
        .content
        .contains("OWNED_PROFILE_SECRET_SENTINEL"));
    assert!(!gemini_profile
        .content
        .contains("UNOWNED_PROFILE_SECRET_SENTINEL"));
}

#[test]
#[serial]
fn external_settings_and_oauth_migrate_without_copying_master_skill_files() {
    let temp = tempfile::tempdir().expect("temp directory");
    std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());
    let source_dir = temp.path().join("official");
    std::fs::create_dir_all(source_dir.join("skills/legacy-skill")).expect("create source dirs");
    let source_path = source_dir.join("cc-switch.db");
    create_v11_source(&source_path);

    std::fs::write(
        source_dir.join("settings.json"),
        serde_json::to_vec_pretty(&json!({
            "skillStorageLocation": "cc_switch",
            "webdavSync": {
                "enabled": true,
                "autoSync": true,
                "baseUrl": "https://dav.invalid",
                "username": "migration-user",
                "password": "WEBDAV_SECRET",
                "remoteRoot": "cc-switch-sync",
                "profile": "work"
            }
        }))
        .expect("serialize external settings"),
    )
    .expect("write external settings");
    std::fs::write(
        source_dir.join("codex_oauth_auth.json"),
        serde_json::to_vec_pretty(&json!({
            "version": 1,
            "accounts": {
                "account-1": {
                    "account_id": "account-1",
                    "email": "user@example.invalid",
                    "refresh_token": "OAUTH_REFRESH_SECRET",
                    "authenticated_at": 1700000000
                }
            },
            "default_account_id": "account-1"
        }))
        .expect("serialize OAuth store"),
    )
    .expect("write OAuth store");
    std::fs::write(
        source_dir.join("skills/legacy-skill/SKILL.md"),
        b"# Legacy Skill\n\nsource content\n",
    )
    .expect("write source skill");

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect external source");
    let lite_dir = temp.path().join(".k-switch");
    std::fs::create_dir_all(&lite_dir).expect("create Lite directory");
    let lite = Database::memory().expect("create Lite database");
    let report = OfficialMigrationService::migrate(&lite, &source).expect("migrate external data");

    let migrated_settings: serde_json::Value = serde_json::from_slice(
        &std::fs::read(lite_dir.join("settings.json")).expect("read Lite settings"),
    )
    .expect("parse Lite settings");
    assert_eq!(
        migrated_settings["webdavSync"]["remoteRoot"],
        "k-switch-sync"
    );
    assert_eq!(migrated_settings["webdavSync"]["password"], "WEBDAV_SECRET");
    // 官方母本的 Skill 文件不再复制进 Lite 私有目录：磁盘发现直接读取各应用位置
    assert!(!lite_dir.join("skills/legacy-skill/SKILL.md").exists());
    assert_eq!(
        std::fs::read(source_dir.join("skills/legacy-skill/SKILL.md")).expect("read source skill"),
        b"# Legacy Skill\n\nsource content\n"
    );
    let oauth: serde_json::Value = serde_json::from_slice(
        &std::fs::read(lite_dir.join("codex_oauth_auth.json")).expect("read Lite OAuth store"),
    )
    .expect("parse Lite OAuth store");
    assert_eq!(oauth["migrationOrigin"], "official-cc-switch");
    assert_eq!(report.oauth_accounts_imported, 1);
    assert!(!report.oauth_relogin_required);
    assert!(!serde_json::to_string(&report)
        .expect("serialize migration report")
        .contains("OAUTH_REFRESH_SECRET"));

    assert_eq!(
        std::fs::read(source_dir.join("settings.json")).expect("read source settings"),
        serde_json::to_vec_pretty(&json!({
            "skillStorageLocation": "cc_switch",
            "webdavSync": {
                "enabled": true,
                "autoSync": true,
                "baseUrl": "https://dav.invalid",
                "username": "migration-user",
                "password": "WEBDAV_SECRET",
                "remoteRoot": "cc-switch-sync",
                "profile": "work"
            }
        }))
        .expect("serialize source settings")
    );
    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[test]
#[serial]
fn legacy_copilot_account_is_normalized_for_offline_lite_loading() {
    let temp = tempfile::tempdir().expect("temp directory");
    std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());
    let source_dir = temp.path().join("official");
    std::fs::create_dir_all(&source_dir).expect("create official directory");
    let source_path = source_dir.join("cc-switch.db");
    create_v11_source(&source_path);

    let source_store = serde_json::to_vec_pretty(&json!({
        "github_token": "COPILOT_GITHUB_TOKEN_SENTINEL",
        "authenticated_at": 1700000000
    }))
    .expect("serialize legacy Copilot store");
    std::fs::write(source_dir.join("copilot_auth.json"), &source_store)
        .expect("write legacy Copilot store");

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect official source");
    let lite = Database::memory().expect("create Lite database");
    let report =
        OfficialMigrationService::migrate(&lite, &source).expect("migrate legacy Copilot account");

    let migrated: serde_json::Value = serde_json::from_slice(
        &std::fs::read(temp.path().join(".k-switch/copilot_auth.json"))
            .expect("read Lite Copilot store"),
    )
    .expect("parse Lite Copilot store");
    assert_eq!(migrated["version"], 3);
    assert_eq!(migrated["default_account_id"], "0");
    assert_eq!(
        migrated["accounts"]["0"]["github_token"],
        "COPILOT_GITHUB_TOKEN_SENTINEL"
    );
    assert_eq!(migrated["accounts"]["0"]["user"]["id"], 0);
    assert_eq!(migrated["accounts"]["0"]["needs_relogin"], true);
    assert_eq!(migrated["migrationOrigin"], "official-cc-switch");
    assert!(migrated.get("github_token").is_none());
    assert_eq!(report.oauth_accounts_imported, 1);
    assert!(report.oauth_relogin_required);
    assert_eq!(
        std::fs::read(source_dir.join("copilot_auth.json")).expect("reread official store"),
        source_store
    );

    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[test]
fn future_schema_is_listed_but_refused_without_reading_unknown_fields() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("future.db");
    let conn = Connection::open(&source_path).expect("create future source");
    conn.execute_batch(
        "PRAGMA user_version = 12;
         CREATE TABLE future_credentials (secret TEXT);
         INSERT INTO future_credentials VALUES ('FUTURE_SENTINEL_SECRET');",
    )
    .expect("create future schema");
    drop(conn);
    let before = std::fs::read(&source_path).expect("read future source");

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect future source read-only");
    assert_eq!(
        source.support_state,
        OfficialSourceSupport::UnsupportedFuture
    );
    let lite = Database::memory().expect("create Lite database");
    let gate =
        OfficialMigrationService::probe(&lite, vec![source.clone()]).expect("probe future source");
    assert_eq!(gate.status, MigrationGateStatus::DecisionRequired);

    let error = OfficialMigrationService::migrate(&lite, &source)
        .expect_err("future schema must be rejected")
        .to_string();
    assert!(error.contains("v12"));
    assert!(!error.contains("FUTURE_SENTINEL_SECRET"));
    assert_eq!(
        std::fs::read(&source_path).expect("read source after refusal"),
        before
    );
}

#[test]
fn legacy_json_uses_the_same_provider_snapshot_and_preserves_selection() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("config.json");
    std::fs::write(
        &source_path,
        serde_json::to_vec_pretty(&json!({
            "version": 2,
            "claude": {
                "current": "legacy-provider",
                "providers": {
                    "legacy-provider": {
                        "id": "legacy-provider",
                        "name": "Legacy Provider",
                        "settingsConfig": {
                            "env": {
                                "ANTHROPIC_AUTH_TOKEN": "LEGACY_SENTINEL",
                                "ANTHROPIC_BASE_URL": "https://legacy.invalid"
                            }
                        },
                        "sortIndex": 4,
                        "notes": "legacy note",
                        "meta": {
                            "customEndpoints": {
                                "https://legacy-endpoint.invalid": {"addedAt": 9}
                            }
                        }
                    }
                }
            }
        }))
        .expect("serialize legacy source"),
    )
    .expect("write legacy source");

    let source = OfficialMigrationService::inspect_legacy_json_source(&source_path)
        .expect("inspect legacy JSON");
    let lite = Database::memory().expect("create Lite database");
    let report = OfficialMigrationService::migrate(&lite, &source)
        .expect("migrate legacy JSON through normalized snapshot");

    assert_eq!(report.providers_imported, 1);
    let provider = lite
        .get_provider_by_id("legacy-provider", "claude")
        .expect("read legacy provider")
        .expect("legacy provider exists");
    assert_eq!(provider.sort_index, Some(4));
    assert_eq!(provider.notes.as_deref(), Some("legacy note"));
    assert_eq!(
        lite.get_current_provider("claude")
            .expect("read legacy selection")
            .as_deref(),
        Some("legacy-provider")
    );
}

#[test]
#[serial]
fn legacy_json_merges_per_app_mcp_flags_and_imports_installed_skills() {
    let temp = tempfile::tempdir().expect("temp directory");
    std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());
    let source_path = temp.path().join("config.json");
    std::fs::write(
        &source_path,
        serde_json::to_vec_pretty(&json!({
            "version": 2,
            "claude": {
                "current": "",
                "providers": {}
            },
            "mcp": {
                "claude": {
                    "servers": {
                        "shared": {
                            "name": "Shared MCP",
                            "server": {"command": "node", "args": ["claude.js"]},
                            "enabled": true
                        }
                    }
                },
                "codex": {
                    "servers": {
                        "shared": {"enabled": true}
                    }
                }
            },
            "skills": {
                "skills": {
                    "legacy-skill": {
                        "installed": true,
                        "installedAt": "2025-01-01T00:00:00Z"
                    }
                },
                "repos": []
            }
        }))
        .expect("serialize legacy source"),
    )
    .expect("write legacy source");

    let source = OfficialMigrationService::inspect_legacy_json_source(&source_path)
        .expect("inspect legacy source");
    let lite = Database::memory().expect("create Lite database");
    OfficialMigrationService::migrate(&lite, &source).expect("migrate legacy integrations");

    let mcp = lite
        .get_all_mcp_servers()
        .expect("read migrated MCP")
        .into_values()
        .find(|server| server.id == "shared")
        .expect("merged MCP server");
    assert!(mcp.apps.claude);
    assert!(mcp.apps.codex);
    // AC4 (issue 028)：MCP 表导入降级为辅助元数据，不再携带 server_config 内容。
    assert!(
        mcp.server
            .get("command")
            .map(serde_json::Value::is_null)
            .unwrap_or(true),
        "server_config content must not migrate"
    );

    let skills = lite
        .get_all_installed_skills()
        .expect("read migrated skills");
    assert!(skills
        .values()
        .any(|skill| skill.directory == "legacy-skill"));

    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[test]
fn multiple_sources_require_selection_and_only_the_selected_source_is_imported() {
    let temp = tempfile::tempdir().expect("temp directory");
    let first_path = temp.path().join("first.db");
    let second_path = temp.path().join("second.db");
    create_versioned_source(&first_path, 11, "from-first");
    create_versioned_source(&second_path, 11, "from-second");
    let first =
        OfficialMigrationService::inspect_sqlite_source(&first_path).expect("inspect first source");
    let second = OfficialMigrationService::inspect_sqlite_source(&second_path)
        .expect("inspect second source");
    let lite = Database::memory().expect("create Lite database");

    let gate = OfficialMigrationService::probe(&lite, vec![first, second.clone()])
        .expect("probe multiple sources");
    assert_eq!(gate.status, MigrationGateStatus::SourceSelectionRequired);
    assert_eq!(gate.sources.len(), 2);

    OfficialMigrationService::migrate(&lite, &second).expect("migrate selected source");
    assert!(lite
        .get_provider_by_id("from-second", "claude")
        .expect("read selected provider")
        .is_some());
    assert!(lite
        .get_provider_by_id("from-first", "claude")
        .expect("read unselected provider")
        .is_none());
}

#[test]
fn a_source_changed_after_discovery_aborts_and_remains_retryable() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("mutable.db");
    create_versioned_source(&source_path, 11, "before-change");
    let stale_source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect source before mutation");

    let conn = Connection::open(&source_path).expect("reopen source for external mutation");
    conn.execute(
        "INSERT INTO providers (id, app_type, name, settings_config, is_current)
         VALUES ('after-change', 'codex', 'Changed', '{}', 0)",
        [],
    )
    .expect("mutate official source");
    drop(conn);

    let lite = Database::memory().expect("create Lite database");
    let error = OfficialMigrationService::migrate(&lite, &stale_source)
        .expect_err("changed source must abort")
        .to_string();
    assert!(error.contains("changed"));
    assert!(lite
        .get_provider_by_id("before-change", "claude")
        .expect("read rolled back provider")
        .is_none());

    let fresh_source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect source again");
    let report =
        OfficialMigrationService::migrate(&lite, &fresh_source).expect("retry stable source");
    assert_eq!(report.providers_imported, 2);
}

#[test]
fn a_wal_only_source_change_aborts_before_import() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("wal-source.db");
    let conn = Connection::open(&source_path).expect("create WAL source");
    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        PRAGMA wal_autocheckpoint = 0;
        PRAGMA user_version = 11;
        CREATE TABLE providers (
            id TEXT NOT NULL,
            app_type TEXT NOT NULL,
            name TEXT NOT NULL,
            settings_config TEXT NOT NULL,
            is_current BOOLEAN NOT NULL DEFAULT 0,
            PRIMARY KEY (id, app_type)
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT);
        INSERT INTO providers VALUES ('before-wal', 'claude', 'Before', '{}', 1);
        "#,
    )
    .expect("create WAL schema");

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect source before WAL mutation");
    let database_bytes = std::fs::read(&source_path).expect("read database before mutation");
    conn.execute(
        "INSERT INTO providers VALUES ('after-wal', 'codex', 'After', '{}', 0)",
        [],
    )
    .expect("append WAL-only mutation");
    assert_eq!(
        std::fs::read(&source_path).expect("read database after mutation"),
        database_bytes,
        "the main database file must remain byte-identical for this regression"
    );

    let lite = Database::memory().expect("create Lite database");
    let error = OfficialMigrationService::migrate(&lite, &source)
        .expect_err("a changed WAL must invalidate the discovered source")
        .to_string();
    assert!(error.contains("changed"));
    assert!(lite
        .get_provider_by_id("before-wal", "claude")
        .expect("read destination after rejection")
        .is_none());
}

#[test]
fn malformed_provider_diagnostics_never_include_source_secrets() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("malformed.db");
    let conn = Connection::open(&source_path).expect("create malformed source");
    conn.execute_batch(
        r#"
        PRAGMA user_version = 11;
        CREATE TABLE providers (
            id TEXT NOT NULL,
            app_type TEXT NOT NULL,
            name TEXT NOT NULL,
            settings_config TEXT NOT NULL,
            is_current BOOLEAN NOT NULL DEFAULT 0,
            PRIMARY KEY (id, app_type)
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT);
        INSERT INTO providers VALUES (
            'malformed', 'codex', 'Malformed',
            'SENTINEL_MIGRATION_SECRET is not JSON', 1
        );
        "#,
    )
    .expect("create malformed fixture");
    drop(conn);

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("inspect malformed source");
    let lite = Database::memory().expect("create Lite database");
    let error = OfficialMigrationService::migrate(&lite, &source)
        .expect_err("malformed provider must be rejected")
        .to_string();
    assert!(error.contains("settings_config"));
    assert!(!error.contains("SENTINEL_MIGRATION_SECRET"));
}

#[test]
fn a_skills_symlink_cycle_is_fingerprinted_without_recursion() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("official.db");
    create_versioned_source(&source_path, 11, "symlink-source");
    let skills = temp.path().join("skills");
    std::fs::create_dir(&skills).expect("create skills directory");
    let cycle = skills.join("cycle");

    #[cfg(windows)]
    if std::os::windows::fs::symlink_dir(&skills, &cycle).is_err() {
        return;
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(&skills, &cycle).expect("create skills symlink cycle");

    let source = OfficialMigrationService::inspect_sqlite_source(&source_path)
        .expect("fingerprint a source beside a cyclic skills link");
    let lite = Database::memory().expect("create Lite database");
    OfficialMigrationService::migrate(&lite, &source)
        .expect("cyclic links must not recurse during source verification");
}

#[cfg(feature = "test-hooks")]
#[test]
fn representative_user_tables_migrate_but_runtime_tables_do_not() {
    let temp = tempfile::tempdir().expect("temp directory");
    let source_path = temp.path().join("rich.db");
    create_v11_source(&source_path);
    let conn = Connection::open(&source_path).expect("open rich source");
    conn.execute_batch(
        r#"
        INSERT INTO settings VALUES ('codex_default_model_v1', 'official-poison-model');
        CREATE TABLE mcp_servers (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, server_config TEXT NOT NULL,
            description TEXT, homepage TEXT, docs TEXT, tags TEXT NOT NULL DEFAULT '[]',
            enabled_claude BOOLEAN NOT NULL DEFAULT 0, enabled_codex BOOLEAN NOT NULL DEFAULT 0,
            enabled_gemini BOOLEAN NOT NULL DEFAULT 0, enabled_opencode BOOLEAN NOT NULL DEFAULT 0,
            enabled_hermes BOOLEAN NOT NULL DEFAULT 0
        );
        INSERT INTO mcp_servers VALUES (
            'mcp-source', 'Source MCP', '{"command":"node","args":["server.js"]}',
            'description', 'https://mcp.invalid', 'https://docs.invalid', '["source"]',
            1, 0, 0, 0, 0
        );
        CREATE TABLE skills (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT, directory TEXT NOT NULL,
            repo_owner TEXT, repo_name TEXT, repo_branch TEXT DEFAULT 'main', readme_url TEXT,
            enabled_claude BOOLEAN NOT NULL DEFAULT 0, enabled_codex BOOLEAN NOT NULL DEFAULT 0,
            enabled_gemini BOOLEAN NOT NULL DEFAULT 0, enabled_opencode BOOLEAN NOT NULL DEFAULT 0,
            enabled_hermes BOOLEAN NOT NULL DEFAULT 0, installed_at INTEGER NOT NULL DEFAULT 0,
            content_hash TEXT, updated_at INTEGER NOT NULL DEFAULT 0
        );
        INSERT INTO skills VALUES (
            'skill-source', 'Source Skill', 'skill description', 'source-skill',
            'owner', 'repo', 'main', 'https://readme.invalid', 1, 1, 0, 0, 0, 100, 'hash', 101
        );
        CREATE TABLE skill_repos (
            owner TEXT NOT NULL, name TEXT NOT NULL, branch TEXT NOT NULL DEFAULT 'main',
            enabled BOOLEAN NOT NULL DEFAULT 1, PRIMARY KEY (owner, name)
        );
        INSERT INTO skill_repos VALUES ('source-owner', 'source-repo', 'dev', 0);
        CREATE TABLE proxy_config (
            app_type TEXT PRIMARY KEY, proxy_enabled INTEGER NOT NULL DEFAULT 0,
            listen_address TEXT NOT NULL DEFAULT '127.0.0.1', listen_port INTEGER NOT NULL DEFAULT 15721,
            enable_logging INTEGER NOT NULL DEFAULT 1, enabled INTEGER NOT NULL DEFAULT 0,
            auto_failover_enabled INTEGER NOT NULL DEFAULT 0, max_retries INTEGER NOT NULL DEFAULT 3,
            streaming_first_byte_timeout INTEGER NOT NULL DEFAULT 60,
            streaming_idle_timeout INTEGER NOT NULL DEFAULT 120,
            non_streaming_timeout INTEGER NOT NULL DEFAULT 600,
            circuit_failure_threshold INTEGER NOT NULL DEFAULT 4,
            circuit_success_threshold INTEGER NOT NULL DEFAULT 2,
            circuit_timeout_seconds INTEGER NOT NULL DEFAULT 60,
            circuit_error_rate_threshold REAL NOT NULL DEFAULT 0.6,
            circuit_min_requests INTEGER NOT NULL DEFAULT 10,
            default_cost_multiplier TEXT NOT NULL DEFAULT '1',
            pricing_model_source TEXT NOT NULL DEFAULT 'response',
            live_takeover_active INTEGER NOT NULL DEFAULT 0
        );
        INSERT INTO proxy_config (
            app_type, proxy_enabled, listen_address, listen_port, enable_logging, enabled,
            auto_failover_enabled, max_retries, streaming_first_byte_timeout,
            streaming_idle_timeout, non_streaming_timeout, circuit_failure_threshold,
            circuit_success_threshold, circuit_timeout_seconds, circuit_error_rate_threshold,
            circuit_min_requests, default_cost_multiplier, pricing_model_source, live_takeover_active
        ) VALUES ('claude', 1, '127.0.0.1', 15721, 0, 1, 1, 9, 91, 181, 601, 9, 4, 91, 0.8, 16, '2', 'request', 1);
        CREATE TABLE model_pricing (
            model_id TEXT PRIMARY KEY, display_name TEXT NOT NULL,
            input_cost_per_million TEXT NOT NULL, output_cost_per_million TEXT NOT NULL,
            cache_read_cost_per_million TEXT NOT NULL DEFAULT '0',
            cache_creation_cost_per_million TEXT NOT NULL DEFAULT '0'
        );
        INSERT INTO model_pricing VALUES ('source-model', 'Source Model', '1.2', '3.4', '0.5', '0.6');
        CREATE TABLE proxy_request_logs (
            request_id TEXT PRIMARY KEY, provider_id TEXT NOT NULL, app_type TEXT NOT NULL,
            model TEXT NOT NULL, created_at INTEGER NOT NULL
        );
        INSERT INTO proxy_request_logs VALUES (
            'request-runtime', 'official-claude', 'claude', 'source-model', 100
        );
        CREATE TABLE stream_check_logs (
            id INTEGER PRIMARY KEY, provider_id TEXT NOT NULL, tested_at INTEGER NOT NULL
        );
        INSERT INTO stream_check_logs VALUES (1, 'official-claude', 100);
        CREATE TABLE usage_daily_rollups (
            date TEXT NOT NULL, app_type TEXT NOT NULL, provider_id TEXT NOT NULL,
            model TEXT NOT NULL, request_count INTEGER NOT NULL,
            PRIMARY KEY (date, app_type, provider_id, model)
        );
        INSERT INTO usage_daily_rollups VALUES (
            '2026-01-01', 'claude', 'official-claude', 'source-model', 99
        );
        CREATE TABLE session_log_sync (
            file_path TEXT PRIMARY KEY, last_modified INTEGER NOT NULL,
            last_line_offset INTEGER NOT NULL, last_synced_at INTEGER NOT NULL
        );
        INSERT INTO session_log_sync VALUES ('SESSION_SCAN_CURSOR_SENTINEL', 1, 2, 3);
        CREATE TABLE common_config_profiles (
            id TEXT PRIMARY KEY, app_type TEXT NOT NULL, name TEXT NOT NULL,
            content TEXT NOT NULL, is_default BOOLEAN NOT NULL DEFAULT 0,
            created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
        );
        INSERT INTO common_config_profiles VALUES (
            'source-profile', 'claude', 'source-profile', '{"includeCoAuthoredBy":true}', 0, 100, 101
        );
        CREATE TABLE provider_health (
            provider_id TEXT NOT NULL, app_type TEXT NOT NULL, is_healthy INTEGER NOT NULL,
            consecutive_failures INTEGER NOT NULL, updated_at TEXT NOT NULL,
            PRIMARY KEY (provider_id, app_type)
        );
        INSERT INTO provider_health VALUES ('official-claude', 'claude', 0, 99, 'now');
        CREATE TABLE prompts (
            id TEXT NOT NULL, app_type TEXT NOT NULL, name TEXT NOT NULL, content TEXT NOT NULL,
            enabled INTEGER NOT NULL DEFAULT 1, PRIMARY KEY (id, app_type)
        );
        INSERT INTO prompts VALUES ('prompt-runtime', 'claude', 'Runtime prompt', 'must not migrate', 1);
        CREATE TABLE proxy_live_backup (
            app_type TEXT PRIMARY KEY, original_config TEXT NOT NULL, backed_up_at TEXT NOT NULL
        );
        INSERT INTO proxy_live_backup VALUES ('claude', '{"secret":"runtime"}', 'now');
        "#,
    )
    .expect("create rich source tables");
    drop(conn);

    let source =
        OfficialMigrationService::inspect_sqlite_source(&source_path).expect("inspect rich source");
    let lite = Database::memory().expect("create Lite database");
    OfficialMigrationService::migrate(&lite, &source).expect("migrate rich source");

    assert_eq!(lite.get_all_mcp_servers().expect("read MCP").len(), 1);
    assert!(lite
        .get_all_installed_skills()
        .expect("read Skills")
        .contains_key("skill-source"));
    assert!(lite
        .get_skill_repos()
        .expect("read Skill repos")
        .iter()
        .any(|repo| repo.owner == "source-owner" && repo.name == "source-repo"));
    assert_eq!(
        lite.get_global_proxy_url().expect("read global proxy"),
        None,
        "the fixture does not set a global proxy URL"
    );
    assert_eq!(
        lite.get_codex_default_model()
            .expect("read Lite-owned Codex default model"),
        "gpt-6-astra",
        "official migration must not import the Lite-owned default-model setting"
    );
    assert!(lite
        .get_setting("codex_default_model_v1")
        .expect("inspect Lite-owned setting")
        .is_none());
    let profile_content = lite
        .list_common_config_profiles("claude")
        .expect("read common profiles")
        .into_iter()
        .find(|profile| profile.id == "source-profile")
        .expect("migrated common profile")
        .content;
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&profile_content)
            .expect("parse migrated common profile"),
        json!({"includeCoAuthoredBy": true})
    );

    let runtime = tokio::runtime::Runtime::new().expect("create runtime");
    let proxy = runtime
        .block_on(lite.get_proxy_config_for_app("claude"))
        .expect("read proxy policy");
    assert_eq!(proxy.max_retries, 9);
    assert_eq!(proxy.streaming_first_byte_timeout, 91);
    assert!(!proxy.enabled, "proxy takeover state must reset");
    assert!(
        runtime
            .block_on(lite.get_global_proxy_config())
            .expect("read global proxy policy")
            .listen_port
            == 15731,
        "the official default proxy port must map to Lite's default"
    );
    assert!(lite
        .get_setting("official_migration_decision_v1")
        .expect("read migration decision")
        .is_some());

    let runtime_counts = lite
        .runtime_record_counts_for_test()
        .expect("read destination runtime-record counts");
    for table in [
        "provider_health",
        "stream_check_logs",
        "prompts",
        "proxy_live_backup",
    ] {
        assert_eq!(runtime_counts[table], 0, "{table} must not migrate");
    }
    // token 使用统计表已随 ADR 0009 移除（v14 迁移 DROP），断言不存在
    for table in [
        "proxy_request_logs",
        "model_pricing",
        "usage_daily_rollups",
        "session_log_sync",
    ] {
        assert!(
            !lite
                .table_exists_for_test(table)
                .expect("query sqlite_master"),
            "{table} must be dropped by v14 (ADR 0009)"
        );
    }
}
