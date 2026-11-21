//! Provider service module
//!
//! Handles provider CRUD operations, switching, and configuration management.

mod common_config;
mod endpoints;
mod gemini_auth;
mod live;

use indexmap::IndexMap;
use regex::Regex;
use serde::Deserialize;
use serde_json::Value;

use crate::app_config::AppType;
use crate::codex_config::backfill_codex_top_level_route_fields;
use crate::error::AppError;
use crate::provider::{NewProviderCommonConfigPolicy, Provider};
use crate::services::mcp::McpService;
use crate::settings::CustomEndpoint;
use crate::store::AppState;

// Re-export sub-module functions for external access
pub use live::{
    import_default_config, import_hermes_providers_from_live, import_openclaw_providers_from_live,
    import_opencode_providers_from_live, read_live_settings,
    should_import_default_config_on_startup, sync_current_to_live,
};

// Internal re-exports (pub(crate))
pub(crate) use live::sanitize_claude_settings_for_live;
pub(crate) use live::{
    build_effective_settings_with_common_config, normalize_provider_common_config_for_storage,
    provider_exists_in_live_config,
    remove_common_config_from_settings as remove_common_config_from_settings_for_migration,
    strip_common_config_from_live_settings, sync_current_provider_for_app_to_live,
    write_live_with_common_config,
};

// Internal re-exports
#[cfg(feature = "test-hooks")]
use common_config::inject_common_config_transaction_fault;
use common_config::{
    common_config_content_has_fields, materialize_legacy_forbidden_fields,
    sanitize_extracted_codex_common_config, sanitize_extracted_json_common_config,
    sanitize_legacy_common_config_content, validate_common_config_profile_content_with_kind,
};
pub(crate) use common_config::{
    common_config_content_has_fields as migrate_common_config_content_has_fields,
    materialize_legacy_forbidden_fields as migrate_materialize_legacy_forbidden_fields,
    sanitize_legacy_common_config_content as migrate_sanitize_legacy_common_config_content,
};
#[cfg(feature = "test-hooks")]
pub use common_config::{
    configure_common_config_transaction_faults_for_test, CommonConfigTransactionFault,
};
pub(crate) use live::settings_use_common_config_for_migration as provider_uses_common_config_for_migration;
use live::{
    remove_hermes_provider_from_live, remove_openclaw_provider_from_live,
    remove_opencode_provider_from_live, write_gemini_live,
};

/// Provider business logic service
pub struct ProviderService;

/// Result of a provider switch operation, including any non-fatal warnings
#[derive(Debug, serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SwitchResult {
    pub warnings: Vec<String>,
}

struct CommonConfigLiveTransactionSnapshot {
    live: live::LiveSnapshot,
    proxy_backup: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{get_claude_settings_path, read_json_file, write_json_file};
    use crate::database::Database;
    use crate::provider::ProviderMeta;
    use crate::proxy::types::ProxyConfig;
    use crate::store::AppState;
    use serde_json::json;
    use serial_test::serial;
    use std::env;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, OnceLock};
    use tempfile::TempDir;

    struct TempHome {
        #[allow(dead_code)]
        dir: TempDir,
        original_home: Option<String>,
        original_userprofile: Option<String>,
        original_test_home: Option<String>,
    }

    impl TempHome {
        fn new() -> Self {
            let dir = TempDir::new().expect("failed to create temp home");
            let original_home = env::var("HOME").ok();
            let original_userprofile = env::var("USERPROFILE").ok();
            let original_test_home = env::var("CC_SWITCH_TEST_HOME").ok();

            env::set_var("HOME", dir.path());
            env::set_var("USERPROFILE", dir.path());
            env::set_var("CC_SWITCH_TEST_HOME", dir.path());

            Self {
                dir,
                original_home,
                original_userprofile,
                original_test_home,
            }
        }
    }

    impl Drop for TempHome {
        fn drop(&mut self) {
            match &self.original_home {
                Some(value) => env::set_var("HOME", value),
                None => env::remove_var("HOME"),
            }

            match &self.original_userprofile {
                Some(value) => env::set_var("USERPROFILE", value),
                None => env::remove_var("USERPROFILE"),
            }

            match &self.original_test_home {
                Some(value) => env::set_var("CC_SWITCH_TEST_HOME", value),
                None => env::remove_var("CC_SWITCH_TEST_HOME"),
            }
        }
    }

    fn test_guard() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|err| err.into_inner())
    }

    fn with_test_home<T>(test: impl FnOnce(&AppState, &Path) -> T) -> T {
        let _guard = test_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let old_test_home = std::env::var_os("CC_SWITCH_TEST_HOME");
        let old_home = std::env::var_os("HOME");
        std::env::set_var("CC_SWITCH_TEST_HOME", temp.path());
        std::env::set_var("HOME", temp.path());

        let db = Arc::new(Database::memory().expect("in-memory database"));
        let state = AppState::new(db);
        let result = test(&state, temp.path());

        match old_test_home {
            Some(value) => std::env::set_var("CC_SWITCH_TEST_HOME", value),
            None => std::env::remove_var("CC_SWITCH_TEST_HOME"),
        }
        match old_home {
            Some(value) => std::env::set_var("HOME", value),
            None => std::env::remove_var("HOME"),
        }

        result
    }

    fn openclaw_provider(id: &str) -> Provider {
        Provider {
            id: id.to_string(),
            name: format!("Provider {id}"),
            settings_config: json!({
                "baseUrl": "https://api.deepseek.com",
                "apiKey": "test-key",
                "api": "openai-completions",
                "models": [],
            }),
            website_url: None,
            category: Some("custom".to_string()),
            created_at: Some(1),
            sort_index: Some(0),
            notes: None,
            meta: None,
            in_failover_queue: false,
        }
    }

    fn opencode_provider(id: &str) -> Provider {
        Provider {
            id: id.to_string(),
            name: format!("Provider {id}"),
            settings_config: json!({
                "npm": "@ai-sdk/openai-compatible",
                "name": format!("Provider {id}"),
                "options": {
                    "baseURL": "https://api.example.com/v1",
                    "apiKey": "test-key"
                },
                "models": {
                    "gpt-4o": {
                        "name": "GPT-4o"
                    }
                }
            }),
            website_url: None,
            category: Some("custom".to_string()),
            created_at: Some(1),
            sort_index: Some(0),
            notes: None,
            meta: None,
            in_failover_queue: false,
        }
    }

    fn opencode_omo_provider(id: &str, category: &str) -> Provider {
        let mut settings = serde_json::Map::new();
        settings.insert(
            "agents".to_string(),
            json!({
                "writer": {
                    "model": "gpt-4o-mini"
                }
            }),
        );
        if category == "omo" {
            settings.insert(
                "categories".to_string(),
                json!({
                    "default": ["writer"]
                }),
            );
        }
        settings.insert(
            "otherFields".to_string(),
            json!({
                "theme": "dark"
            }),
        );

        Provider {
            id: id.to_string(),
            name: format!("Provider {id}"),
            settings_config: Value::Object(settings),
            website_url: None,
            category: Some(category.to_string()),
            created_at: Some(1),
            sort_index: Some(0),
            notes: None,
            meta: None,
            in_failover_queue: false,
        }
    }

    fn omo_config_path(home: &Path, category: &str) -> PathBuf {
        home.join(".config").join("opencode").join(match category {
            "omo" => crate::services::omo::STANDARD.preferred_filename,
            "omo-slim" => crate::services::omo::SLIM.preferred_filename,
            other => panic!("unexpected OMO category in test: {other}"),
        })
    }

    #[test]
    fn validate_provider_settings_rejects_missing_auth() {
        let provider = Provider::with_id(
            "codex".into(),
            "Codex".into(),
            json!({ "config": "base_url = \"https://example.com\"" }),
            None,
        );
        let err = ProviderService::validate_provider_settings(&AppType::Codex, &provider)
            .expect_err("missing auth should be rejected");
        assert!(
            err.to_string().contains("auth"),
            "expected auth error, got {err:?}"
        );
    }

    #[test]
    fn extract_credentials_returns_expected_values() {
        let provider = Provider::with_id(
            "claude".into(),
            "Claude".into(),
            json!({
                "env": {
                    "ANTHROPIC_AUTH_TOKEN": "token",
                    "ANTHROPIC_BASE_URL": "https://claude.example"
                }
            }),
            None,
        );
        let (api_key, base_url) =
            ProviderService::extract_credentials(&provider, &AppType::Claude).unwrap();
        assert_eq!(api_key, "token");
        assert_eq!(base_url, "https://claude.example");
    }

    #[test]
    fn extract_claude_common_config_excludes_all_runtime_model_fields() {
        let settings = json!({
            "env": {
                "ANTHROPIC_MODEL": "provider-default",
                "ANTHROPIC_DEFAULT_FABLE_MODEL": "provider-fable",
                "ANTHROPIC_DEFAULT_FABLE_MODEL_NAME": "Provider Fable",
                "ANTHROPIC_DEFAULT_OPUS_MODEL": "provider-opus",
                "ANTHROPIC_DEFAULT_OPUS_MODEL_NAME": "Provider Opus",
                "ANTHROPIC_DEFAULT_SONNET_MODEL": "provider-sonnet",
                "ANTHROPIC_DEFAULT_SONNET_MODEL_NAME": "Provider Sonnet",
                "ANTHROPIC_DEFAULT_HAIKU_MODEL": "provider-haiku",
                "ANTHROPIC_DEFAULT_HAIKU_MODEL_NAME": "Provider Haiku",
                "SAFE_SHARED_SETTING": "keep-me"
            }
        });

        let extracted = ProviderService::extract_common_config_snippet_from_settings(
            AppType::Claude,
            &settings,
        )
        .expect("extract Claude common config");
        let extracted: Value = serde_json::from_str(&extracted).expect("valid JSON");

        assert_eq!(extracted["env"]["SAFE_SHARED_SETTING"], "keep-me");
        for field in [
            "ANTHROPIC_MODEL",
            "ANTHROPIC_DEFAULT_FABLE_MODEL",
            "ANTHROPIC_DEFAULT_FABLE_MODEL_NAME",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL_NAME",
            "ANTHROPIC_DEFAULT_SONNET_MODEL",
            "ANTHROPIC_DEFAULT_SONNET_MODEL_NAME",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL_NAME",
        ] {
            assert!(
                extracted["env"].get(field).is_none(),
                "automatic extraction retained {field}"
            );
        }
    }

    #[test]
    fn extract_codex_common_config_preserves_mcp_servers_base_url() {
        let config_toml = r#"model_provider = "azure"
model = "gpt-4"
disable_response_storage = true

[model_providers.azure]
name = "Azure OpenAI"
base_url = "https://azure.example/v1"
wire_api = "responses"

[mcp_servers.my_server]
base_url = "http://localhost:8080"
"#;

        let settings = json!({ "config": config_toml });
        let extracted = ProviderService::extract_codex_common_config(&settings)
            .expect("extract_codex_common_config should succeed");

        assert!(
            !extracted
                .lines()
                .any(|line| line.trim_start().starts_with("model_provider")),
            "should remove top-level model_provider"
        );
        assert!(
            !extracted
                .lines()
                .any(|line| line.trim_start().starts_with("model =")),
            "should remove top-level model"
        );
        assert!(
            !extracted.contains("[model_providers"),
            "should remove entire model_providers table"
        );
        assert!(
            !extracted.contains("base_url"),
            "endpoint fields must not enter a shared profile"
        );
    }

    #[test]
    fn extract_codex_and_gemini_common_config_strips_runtime_and_sensitive_fields() {
        let codex_settings = json!({
            "config": r#"model = "provider-model"
model_reasoning_effort = "high"

[model_providers.vendor]
base_url = "https://vendor.invalid"

[mcp_servers.safe]
command = "echo"
base_url = "http://localhost:1234"
"#
        });
        let codex = ProviderService::extract_codex_common_config(&codex_settings)
            .expect("extract Codex common config");
        assert!(!codex.contains("provider-model"));
        assert!(!codex.contains("model_reasoning_effort"));
        assert!(!codex.contains("model_providers"));
        assert!(!codex.contains("base_url"));
        assert!(codex.contains("command = \"echo\""));

        let gemini_settings = json!({
            "env": {
                "GEMINI_API_KEY": "sensitive-key",
                "GOOGLE_GEMINI_BASE_URL": "https://gemini.invalid",
                "GEMINI_MODEL": "provider-model",
                "SAFE_FLAG": "1"
            }
        });
        let gemini = ProviderService::extract_gemini_common_config(&gemini_settings)
            .expect("extract Gemini common config");
        let gemini: Value = serde_json::from_str(&gemini).expect("valid Gemini JSON");
        assert_eq!(gemini, json!({"SAFE_FLAG": "1"}));
    }

    #[tokio::test]
    #[serial]
    async fn update_current_claude_provider_syncs_live_when_proxy_takeover_detected_without_backup()
    {
        let _home = TempHome::new();
        crate::settings::reload_settings().expect("reload settings");

        let db = Arc::new(Database::memory().expect("init db"));
        let state = AppState::new(db.clone());

        let original = Provider::with_id(
            "p1".into(),
            "Claude A".into(),
            json!({
                "env": {
                    "ANTHROPIC_API_KEY": "token-a",
                    "ANTHROPIC_BASE_URL": "https://api.a.example",
                    "ANTHROPIC_MODEL": "model-a"
                },
                "permissions": { "allow": ["Bash"] }
            }),
            None,
        );
        db.save_provider("claude", &original)
            .expect("save provider");
        db.set_current_provider("claude", "p1")
            .expect("set current provider");
        crate::settings::set_current_provider(&AppType::Claude, Some("p1"))
            .expect("set local current provider");

        db.update_proxy_config(ProxyConfig {
            live_takeover_active: true,
            ..Default::default()
        })
        .await
        .expect("update proxy config");
        {
            let mut config = db
                .get_proxy_config_for_app("claude")
                .await
                .expect("get app proxy config");
            config.enabled = true;
            db.update_proxy_config_for_app(config)
                .await
                .expect("update app proxy config");
        }

        write_json_file(
            &get_claude_settings_path(),
            &json!({
                "env": {
                    "ANTHROPIC_BASE_URL": "http://127.0.0.1:15731",
                    "ANTHROPIC_API_KEY": "CC_SWITCH_LITE_PROXY_MANAGED",
                    "ANTHROPIC_MODEL": "stale-model"
                },
                "permissions": { "allow": ["Bash"] }
            }),
        )
        .expect("seed taken-over live file");

        state
            .proxy_service
            .start()
            .await
            .expect("start proxy service");

        let updated = Provider::with_id(
            "p1".into(),
            "Claude A".into(),
            json!({
                "env": {
                    "ANTHROPIC_API_KEY": "token-updated",
                    "ANTHROPIC_BASE_URL": "https://api.updated.example",
                    "ANTHROPIC_MODEL": "model-updated"
                },
                "permissions": { "allow": ["Read"] }
            }),
            None,
        );

        ProviderService::update(&state, AppType::Claude, None, updated.clone())
            .expect("update current provider");

        let backup = db
            .get_live_backup("claude")
            .await
            .expect("get live backup")
            .expect("backup exists");
        let stored_provider = db
            .get_provider_by_id("p1", "claude")
            .expect("get stored provider")
            .expect("stored provider exists");
        let expected_backup =
            serde_json::to_string(&stored_provider.settings_config).expect("serialize");
        assert_eq!(backup.original_config, expected_backup);

        let live: Value = read_json_file(&get_claude_settings_path()).expect("read live");
        assert_eq!(
            live.get("permissions"),
            updated.settings_config.get("permissions"),
            "provider edits should propagate into Claude live config during takeover"
        );
        assert_eq!(
            live.get("env")
                .and_then(|env| env.get("ANTHROPIC_API_KEY"))
                .and_then(|v| v.as_str()),
            Some("CC_SWITCH_LITE_PROXY_MANAGED"),
            "takeover placeholder should stay intact"
        );
        assert_eq!(
            live.get("env")
                .and_then(|env| env.get("ANTHROPIC_BASE_URL"))
                .and_then(|v| v.as_str()),
            Some("http://127.0.0.1:15731"),
            "proxy base URL should stay intact"
        );
        assert!(
            live.get("env")
                .and_then(|env| env.get("ANTHROPIC_MODEL"))
                .is_none(),
            "model override should be removed in takeover live config"
        );
    }

    #[test]
    #[serial]
    fn rename_rejects_missing_original_provider() {
        with_test_home(|state, _| {
            let original = openclaw_provider("deepseek");
            ProviderService::add(state, AppType::OpenClaw, original.clone(), false)
                .expect("seed db-only provider");

            let mut renamed = original.clone();
            renamed.id = "deepseek-copy".to_string();

            let err = ProviderService::update(
                state,
                AppType::OpenClaw,
                Some("missing-provider"),
                renamed,
            )
            .expect_err("stale originalId should be rejected");

            assert!(
                err.to_string().contains("Original provider"),
                "expected missing original provider error, got {err:?}"
            );
            assert!(
                state
                    .db
                    .get_provider_by_id("deepseek-copy", AppType::OpenClaw.as_str())
                    .expect("query renamed provider")
                    .is_none(),
                "rename must not create a new row when originalId is stale"
            );
        });
    }

    #[test]
    #[serial]
    fn db_only_additive_update_survives_live_config_parse_errors() {
        with_test_home(|state, home| {
            let provider = openclaw_provider("deepseek");
            ProviderService::add(state, AppType::OpenClaw, provider.clone(), false)
                .expect("seed db-only provider");

            let stored = state
                .db
                .get_provider_by_id("deepseek", AppType::OpenClaw.as_str())
                .expect("query stored provider")
                .expect("provider should exist");
            assert_eq!(
                stored
                    .meta
                    .as_ref()
                    .and_then(|meta| meta.live_config_managed),
                Some(false),
                "db-only provider should be marked as not live-managed"
            );

            let openclaw_dir = home.join(".openclaw");
            fs::create_dir_all(&openclaw_dir).expect("create openclaw dir");
            fs::write(openclaw_dir.join("openclaw.json"), "{ invalid json5")
                .expect("write malformed config");

            let mut updated = stored.clone();
            updated.name = "DeepSeek Edited".to_string();
            updated.meta.get_or_insert_with(ProviderMeta::default);

            ProviderService::update(state, AppType::OpenClaw, None, updated)
                .expect("db-only update should ignore live parse errors");

            let saved = state
                .db
                .get_provider_by_id("deepseek", AppType::OpenClaw.as_str())
                .expect("query updated provider")
                .expect("updated provider should exist");
            assert_eq!(saved.name, "DeepSeek Edited");
        });
    }

    #[test]
    #[serial]
    fn sync_current_provider_for_app_skips_db_only_opencode_provider() {
        with_test_home(|state, _| {
            let provider = opencode_provider("db-only-opencode");
            ProviderService::add(state, AppType::OpenCode, provider.clone(), false)
                .expect("seed db-only opencode provider");

            ProviderService::sync_current_provider_for_app(state, AppType::OpenCode)
                .expect("sync additive opencode providers");

            let live_providers = crate::opencode_config::get_providers()
                .expect("read opencode providers after sync");
            assert!(
                !live_providers.contains_key(&provider.id),
                "db-only opencode provider should not be written to live during sync"
            );
        });
    }

    #[test]
    #[serial]
    fn sync_current_provider_for_app_skips_db_only_openclaw_provider() {
        with_test_home(|state, _| {
            let provider = openclaw_provider("db-only-openclaw");
            ProviderService::add(state, AppType::OpenClaw, provider.clone(), false)
                .expect("seed db-only openclaw provider");

            ProviderService::sync_current_provider_for_app(state, AppType::OpenClaw)
                .expect("sync additive openclaw providers");

            let live_providers = crate::openclaw_config::get_providers()
                .expect("read openclaw providers after sync");
            assert!(
                !live_providers.contains_key(&provider.id),
                "db-only openclaw provider should not be written to live during sync"
            );
        });
    }

    #[test]
    #[serial]
    fn sync_current_provider_for_app_preserves_legacy_live_opencode_provider() {
        with_test_home(|state, _| {
            let provider = opencode_provider("legacy-opencode");
            crate::opencode_config::set_provider(&provider.id, provider.settings_config.clone())
                .expect("seed opencode live provider");
            state
                .db
                .save_provider(AppType::OpenCode.as_str(), &provider)
                .expect("seed legacy opencode provider in db");

            let mut updated = provider.clone();
            updated.settings_config["options"]["apiKey"] = Value::String("updated-key".to_string());
            state
                .db
                .save_provider(AppType::OpenCode.as_str(), &updated)
                .expect("update legacy opencode provider in db");

            ProviderService::sync_current_provider_for_app(state, AppType::OpenCode)
                .expect("sync legacy opencode provider");

            let live_providers =
                crate::opencode_config::get_providers().expect("read opencode providers");
            assert_eq!(
                live_providers
                    .get(&provider.id)
                    .and_then(|config| config.get("options"))
                    .and_then(|options| options.get("apiKey")),
                Some(&Value::String("updated-key".to_string())),
                "legacy provider that already exists in live should still be synced"
            );
        });
    }

    #[test]
    #[serial]
    fn sync_current_provider_for_app_restores_legacy_opencode_provider_after_live_reset() {
        with_test_home(|state, _| {
            let provider = opencode_provider("legacy-opencode-reset");
            state
                .db
                .save_provider(AppType::OpenCode.as_str(), &provider)
                .expect("seed legacy opencode provider in db");

            ProviderService::sync_current_provider_for_app(state, AppType::OpenCode)
                .expect("sync legacy opencode provider after reset");

            let live_providers =
                crate::opencode_config::get_providers().expect("read opencode providers");
            assert!(
                live_providers.contains_key(&provider.id),
                "legacy opencode provider should be restored when live config is reset"
            );
        });
    }

    #[test]
    #[serial]
    fn sync_current_provider_for_app_restores_legacy_openclaw_provider_after_live_reset() {
        with_test_home(|state, _| {
            let mut provider = openclaw_provider("legacy-openclaw-reset");
            provider.settings_config["models"] = json!([
                {
                    "id": "claude-sonnet-4",
                    "name": "Claude Sonnet 4"
                }
            ]);
            state
                .db
                .save_provider(AppType::OpenClaw.as_str(), &provider)
                .expect("seed legacy openclaw provider in db");

            ProviderService::sync_current_provider_for_app(state, AppType::OpenClaw)
                .expect("sync legacy openclaw provider after reset");

            let live_providers =
                crate::openclaw_config::get_providers().expect("read openclaw providers");
            assert!(
                live_providers.contains_key(&provider.id),
                "legacy openclaw provider should be restored when live config is reset"
            );
        });
    }

    #[test]
    #[serial]
    fn import_opencode_providers_from_live_marks_provider_as_live_managed() {
        with_test_home(|state, _| {
            let provider = opencode_provider("imported-opencode");
            crate::opencode_config::set_provider(&provider.id, provider.settings_config.clone())
                .expect("seed opencode live provider");

            let imported = import_opencode_providers_from_live(state)
                .expect("import opencode providers from live");
            assert_eq!(imported, 1);

            let saved = state
                .db
                .get_provider_by_id(&provider.id, AppType::OpenCode.as_str())
                .expect("query imported opencode provider")
                .expect("imported opencode provider should exist");
            assert_eq!(
                saved
                    .meta
                    .as_ref()
                    .and_then(|meta| meta.live_config_managed),
                Some(true),
                "providers imported from live should be treated as live-managed"
            );
        });
    }

    #[test]
    #[serial]
    fn import_openclaw_providers_from_live_marks_provider_as_live_managed() {
        with_test_home(|state, _| {
            let mut provider = openclaw_provider("imported-openclaw");
            provider.settings_config["models"] = json!([
                {
                    "id": "claude-sonnet-4",
                    "name": "Claude Sonnet 4"
                }
            ]);
            crate::openclaw_config::set_provider(&provider.id, provider.settings_config.clone())
                .expect("seed openclaw live provider");

            let imported = import_openclaw_providers_from_live(state)
                .expect("import openclaw providers from live");
            assert_eq!(imported, 1);

            let saved = state
                .db
                .get_provider_by_id(&provider.id, AppType::OpenClaw.as_str())
                .expect("query imported openclaw provider")
                .expect("imported openclaw provider should exist");
            assert_eq!(
                saved
                    .meta
                    .as_ref()
                    .and_then(|meta| meta.live_config_managed),
                Some(true),
                "providers imported from live should be treated as live-managed"
            );
        });
    }

    #[test]
    #[serial]
    fn legacy_additive_provider_still_errors_on_live_config_parse_failure() {
        with_test_home(|state, home| {
            let provider = openclaw_provider("legacy-provider");
            state
                .db
                .save_provider(AppType::OpenClaw.as_str(), &provider)
                .expect("seed legacy provider without live_config_managed marker");

            let openclaw_dir = home.join(".openclaw");
            fs::create_dir_all(&openclaw_dir).expect("create openclaw dir");
            fs::write(openclaw_dir.join("openclaw.json"), "{ invalid json5")
                .expect("write malformed config");

            let mut updated = provider.clone();
            updated.name = "Legacy Edited".to_string();

            let err = ProviderService::update(state, AppType::OpenClaw, None, updated)
                .expect_err("legacy providers should still surface live parse errors");
            assert!(
                err.to_string().contains("Failed to parse OpenClaw config"),
                "expected parse error, got {err:?}"
            );
        });
    }

    #[test]
    #[serial]
    fn update_persists_non_current_omo_variants_in_database() {
        with_test_home(|state, _| {
            for category in ["omo", "omo-slim"] {
                let provider = opencode_omo_provider(&format!("{category}-provider"), category);
                state
                    .db
                    .save_provider(AppType::OpenCode.as_str(), &provider)
                    .unwrap_or_else(|err| panic!("seed {category} provider: {err}"));

                let mut updated = provider.clone();
                updated.name = format!("Updated {category}");
                updated.settings_config["agents"]["writer"]["model"] =
                    Value::String(format!("{category}-next-model"));

                ProviderService::update(state, AppType::OpenCode, None, updated)
                    .unwrap_or_else(|err| panic!("update {category} provider: {err}"));

                let saved = state
                    .db
                    .get_provider_by_id(&provider.id, AppType::OpenCode.as_str())
                    .unwrap_or_else(|err| panic!("query updated {category} provider: {err}"))
                    .unwrap_or_else(|| panic!("{category} provider should exist"));

                assert_eq!(saved.name, format!("Updated {category}"));
                assert_eq!(
                    saved.settings_config["agents"]["writer"]["model"],
                    Value::String(format!("{category}-next-model")),
                    "{category} updates should persist in the database"
                );
            }
        });
    }

    #[test]
    #[serial]
    fn update_current_omo_variant_rewrites_config_from_saved_provider() {
        with_test_home(|state, home| {
            for category in ["omo", "omo-slim"] {
                let provider = opencode_omo_provider(&format!("{category}-current"), category);
                state
                    .db
                    .save_provider(AppType::OpenCode.as_str(), &provider)
                    .unwrap_or_else(|err| panic!("seed current {category} provider: {err}"));
                state
                    .db
                    .set_omo_provider_current(AppType::OpenCode.as_str(), &provider.id, category)
                    .unwrap_or_else(|err| panic!("set current {category} provider: {err}"));

                let mut updated = provider.clone();
                updated.name = format!("Current {category} updated");
                updated.settings_config["agents"]["writer"]["model"] =
                    Value::String(format!("{category}-saved-model"));
                updated.settings_config["otherFields"]["theme"] =
                    Value::String(format!("{category}-light"));

                ProviderService::update(state, AppType::OpenCode, None, updated)
                    .unwrap_or_else(|err| panic!("update current {category} provider: {err}"));

                let saved = state
                    .db
                    .get_provider_by_id(&provider.id, AppType::OpenCode.as_str())
                    .unwrap_or_else(|err| panic!("query current {category} provider: {err}"))
                    .unwrap_or_else(|| panic!("current {category} provider should exist"));
                assert_eq!(saved.name, format!("Current {category} updated"));

                let written = fs::read_to_string(omo_config_path(home, category))
                    .unwrap_or_else(|err| panic!("read written {category} config: {err}"));
                let written_json: Value = serde_json::from_str(&written)
                    .unwrap_or_else(|err| panic!("parse written {category} config: {err}"));

                assert_eq!(
                    written_json["agents"]["writer"]["model"],
                    Value::String(format!("{category}-saved-model")),
                    "{category} config should be written from the saved provider state"
                );
                assert_eq!(
                    written_json["theme"],
                    Value::String(format!("{category}-light")),
                    "{category} top-level config should reflect updated otherFields"
                );
            }
        });
    }

    #[test]
    #[serial]
    fn update_current_omo_variant_does_not_persist_database_when_file_write_fails() {
        with_test_home(|state, home| {
            let provider = opencode_omo_provider("omo-current", "omo");
            state
                .db
                .save_provider(AppType::OpenCode.as_str(), &provider)
                .unwrap_or_else(|err| panic!("seed current omo provider: {err}"));
            state
                .db
                .set_omo_provider_current(AppType::OpenCode.as_str(), &provider.id, "omo")
                .unwrap_or_else(|err| panic!("set current omo provider: {err}"));

            let config_dir = home.join(".config").join("opencode");
            fs::create_dir_all(config_dir.parent().expect("config dir parent"))
                .expect("create .config dir");
            fs::write(&config_dir, "not a directory").expect("block opencode config dir");

            let mut updated = provider.clone();
            updated.name = "Current omo updated".to_string();
            updated.settings_config["agents"]["writer"]["model"] =
                Value::String("omo-saved-model".to_string());

            ProviderService::update(state, AppType::OpenCode, None, updated)
                .expect_err("update should fail when current omo file write fails");

            let saved = state
                .db
                .get_provider_by_id(&provider.id, AppType::OpenCode.as_str())
                .unwrap_or_else(|err| panic!("query current omo provider: {err}"))
                .unwrap_or_else(|| panic!("current omo provider should exist"));

            assert_eq!(saved.name, provider.name);
            assert_eq!(
                saved.settings_config["agents"]["writer"]["model"],
                provider.settings_config["agents"]["writer"]["model"],
                "database should remain unchanged when file write fails"
            );
        });
    }

    #[test]
    #[serial]
    fn update_current_omo_variant_rolls_back_file_when_plugin_sync_fails() {
        with_test_home(|state, home| {
            let provider = opencode_omo_provider("omo-current", "omo");
            state
                .db
                .save_provider(AppType::OpenCode.as_str(), &provider)
                .unwrap_or_else(|err| panic!("seed current omo provider: {err}"));
            state
                .db
                .set_omo_provider_current(AppType::OpenCode.as_str(), &provider.id, "omo")
                .unwrap_or_else(|err| panic!("set current omo provider: {err}"));

            let config_path = omo_config_path(home, "omo");
            fs::create_dir_all(config_path.parent().expect("omo config parent"))
                .expect("create omo config dir");
            let previous_content = serde_json::to_string_pretty(&json!({
                "theme": "legacy-live-theme",
                "agents": {
                    "writer": {
                        "model": "legacy-live-model"
                    }
                },
                "categories": {
                    "default": ["writer"]
                }
            }))
            .expect("serialize previous config");
            fs::write(&config_path, &previous_content).expect("seed previous omo config");

            let opencode_config_path = home.join(".config").join("opencode").join("opencode.json");
            fs::write(&opencode_config_path, "{ invalid json").expect("seed malformed opencode");

            let mut updated = provider.clone();
            updated.name = "Current omo updated".to_string();
            updated.settings_config["agents"]["writer"]["model"] =
                Value::String("omo-saved-model".to_string());
            updated.settings_config["otherFields"]["theme"] =
                Value::String("omo-light".to_string());

            ProviderService::update(state, AppType::OpenCode, None, updated)
                .expect_err("update should fail when plugin sync fails");

            let saved = state
                .db
                .get_provider_by_id(&provider.id, AppType::OpenCode.as_str())
                .unwrap_or_else(|err| panic!("query current omo provider: {err}"))
                .unwrap_or_else(|| panic!("current omo provider should exist"));

            assert_eq!(saved.name, provider.name);
            assert_eq!(
                saved.settings_config["agents"]["writer"]["model"],
                provider.settings_config["agents"]["writer"]["model"],
                "database should remain unchanged when plugin sync fails"
            );

            let written =
                fs::read_to_string(&config_path).expect("read rolled back omo config content");
            assert_eq!(
                written, previous_content,
                "OMO config should roll back to its previous on-disk contents"
            );
        });
    }

    #[test]
    #[serial]
    fn list_backfills_codex_top_level_route_fields_and_persists() {
        with_test_home(|state, _home| {
            let corrupted = r#"model_provider = "custom"
model = "gpt-5.6-sol"
base_url = "https://anyrouter.top/v1"
wire_api = "responses"

[approval]
approval_policy = "never"
"#;
            let provider = Provider {
                id: "corrupted".to_string(),
                name: "Corrupted".to_string(),
                settings_config: json!({ "config": corrupted, "auth": {} }),
                category: Some("custom".to_string()),
                website_url: None,
                notes: None,
                meta: None,
                sort_index: None,
                created_at: None,
                in_failover_queue: false,
            };
            state
                .db
                .save_provider(AppType::Codex.as_str(), &provider)
                .expect("save corrupted provider");

            // list 触发归位
            let listed = ProviderService::list(state, AppType::Codex).expect("list providers");
            let backfilled = listed
                .get("corrupted")
                .and_then(|p| p.settings_config.get("config"))
                .and_then(Value::as_str)
                .expect("backfilled config");
            assert!(
                !backfilled
                    .split('[')
                    .next()
                    .unwrap_or("")
                    .contains("base_url"),
                "top-level base_url should be gone"
            );
            assert!(backfilled.contains("[model_providers.custom]"));

            // 已持久化到 DB
            let stored = state
                .db
                .get_provider_by_id("corrupted", AppType::Codex.as_str())
                .expect("read stored provider")
                .expect("stored provider exists");
            let stored_config = stored
                .settings_config
                .get("config")
                .and_then(Value::as_str)
                .expect("stored config");
            assert!(
                !stored_config
                    .split('[')
                    .next()
                    .unwrap_or("")
                    .contains("base_url"),
                "DB should hold the backfilled config"
            );
            assert!(stored_config.contains("[model_providers.custom]"));
        });
    }

    #[test]
    #[serial]
    fn update_promotes_legacy_common_content_to_profile_when_no_profile_selected() {
        with_test_home(|state, _home| {
            // 无 profile 的 codex 供应商,存储配置残留通用内容(旧快照)
            let legacy = r#"model_provider = "custom"
model = "gpt-5.6-sol"
approval_policy = "never"
sandbox_mode = "danger-full-access"

[model_providers.custom]
name = "custom"
base_url = "https://anyrouter.top/v1"
wire_api = "responses"

[mcp_servers.ctx]
command = "npx"
"#;
            let existing = Provider::with_id(
                "legacy".into(),
                "Legacy".into(),
                json!({ "config": legacy, "auth": {} }),
                None,
            );
            state
                .db
                .save_provider(AppType::Codex.as_str(), &existing)
                .expect("seed legacy provider");

            // 提交路由-only 配置(042 后的保存形态)
            let routing_only = r#"model_provider = "custom"

[model_providers.custom]
name = "custom"
base_url = "https://anyrouter.top/v1"
wire_api = "responses"
"#;
            let updated = Provider::with_id(
                "legacy".into(),
                "Legacy".into(),
                json!({ "config": routing_only, "auth": {} }),
                None,
            );

            ProviderService::update(state, AppType::Codex, None, updated).expect("update provider");

            // 已建自建档案并改引用;存储只含路由
            let stored = state
                .db
                .get_provider_by_id("legacy", AppType::Codex.as_str())
                .expect("read stored provider")
                .expect("stored provider exists");
            let profile_id = stored
                .meta
                .as_ref()
                .and_then(|m| m.common_config_profile_id.clone())
                .expect("provider should reference the promoted profile");
            let profile = state
                .db
                .get_common_config_profile(AppType::Codex.as_str(), &profile_id)
                .expect("read profile")
                .expect("profile exists");
            assert!(
                profile.content.contains("approval_policy"),
                "common content should be in the profile"
            );
            assert!(
                profile.content.contains("mcp_servers.ctx"),
                "mcp server should be in the profile"
            );

            let stored_config = stored
                .settings_config
                .get("config")
                .and_then(Value::as_str)
                .expect("stored config");
            assert!(
                !stored_config
                    .split('[')
                    .next()
                    .unwrap_or("")
                    .contains("approval_policy"),
                "storage should be routing-only"
            );
            assert!(stored_config.contains("[model_providers.custom]"));
        });
    }

    #[test]
    #[serial]
    fn update_does_not_create_profile_when_no_legacy_common_content() {
        with_test_home(|state, _home| {
            let routing_only = r#"model_provider = "custom"

[model_providers.custom]
name = "custom"
base_url = "https://anyrouter.top/v1"
"#;
            let existing = Provider::with_id(
                "clean".into(),
                "Clean".into(),
                json!({ "config": routing_only, "auth": {} }),
                None,
            );
            state
                .db
                .save_provider(AppType::Codex.as_str(), &existing)
                .expect("seed clean provider");

            let updated = Provider::with_id(
                "clean".into(),
                "Clean".into(),
                json!({ "config": routing_only, "auth": {} }),
                None,
            );
            ProviderService::update(state, AppType::Codex, None, updated).expect("update provider");

            let stored = state
                .db
                .get_provider_by_id("clean", AppType::Codex.as_str())
                .expect("read stored")
                .expect("stored exists");
            assert!(
                stored
                    .meta
                    .as_ref()
                    .and_then(|m| m.common_config_profile_id.as_deref())
                    .is_none(),
                "no profile should be created when there is no legacy common content"
            );
        });
    }
}

impl ProviderService {
    pub fn get_codex_default_model(state: &AppState) -> Result<String, AppError> {
        state.db.get_codex_default_model()
    }

    pub fn set_codex_default_model(state: &AppState, model: &str) -> Result<String, AppError> {
        let model = model.trim();
        if model.is_empty() {
            return Err(AppError::InvalidInput(
                "Codex default model cannot be empty".to_string(),
            ));
        }

        let previous_setting = state.db.get_codex_default_model_setting()?;
        let current_provider =
            crate::settings::get_effective_current_provider(state.db.as_ref(), &AppType::Codex)?
                .map(|id| state.db.get_provider_by_id(&id, AppType::Codex.as_str()))
                .transpose()?
                .flatten();
        let previous_effective = current_provider
            .as_ref()
            .map(|provider| {
                live::build_effective_settings_with_common_config(
                    state.db.as_ref(),
                    &AppType::Codex,
                    provider,
                )
            })
            .transpose()?;

        let normalized = state.db.set_codex_default_model(model)?;
        let Some(provider) = current_provider else {
            return Ok(normalized);
        };
        let next_effective = match live::build_effective_settings_with_common_config(
            state.db.as_ref(),
            &AppType::Codex,
            &provider,
        ) {
            Ok(settings) => settings,
            Err(error) => {
                state
                    .db
                    .restore_codex_default_model_setting(previous_setting.as_deref())?;
                return Err(error);
            }
        };
        if previous_effective.as_ref() == Some(&next_effective) {
            return Ok(normalized);
        }

        let live_snapshot = match live::LiveSnapshot::capture(&AppType::Codex) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                state
                    .db
                    .restore_codex_default_model_setting(previous_setting.as_deref())?;
                return Err(error);
            }
        };
        let proxy_config = match futures::executor::block_on(
            state.db.get_proxy_config_for_app(AppType::Codex.as_str()),
        ) {
            Ok(config) => config,
            Err(error) => {
                state
                    .db
                    .restore_codex_default_model_setting(previous_setting.as_deref())?;
                return Err(error);
            }
        };
        let existing_backup =
            match futures::executor::block_on(state.db.get_live_backup(AppType::Codex.as_str())) {
                Ok(backup) => backup,
                Err(error) => {
                    state
                        .db
                        .restore_codex_default_model_setting(previous_setting.as_deref())?;
                    return Err(error);
                }
            };
        let owns_proxy_takeover = proxy_config.enabled
            && existing_backup.is_some()
            && state
                .proxy_service
                .detect_takeover_in_live_config_for_app(&AppType::Codex);
        if proxy_config.enabled && !owns_proxy_takeover {
            state
                .db
                .restore_codex_default_model_setting(previous_setting.as_deref())?;
            futures::executor::block_on(
                state
                    .proxy_service
                    .clear_takeover_state_for_app(AppType::Codex.as_str()),
            )
            .map_err(AppError::Message)?;
            return Err(AppError::Message(
                "codex proxy takeover ownership was lost; disable the foreign proxy before saving"
                    .to_string(),
            ));
        }
        let transaction_snapshot = CommonConfigLiveTransactionSnapshot {
            live: live_snapshot,
            proxy_backup: existing_backup.map(|backup| backup.original_config),
        };

        let write_result = if owns_proxy_takeover {
            futures::executor::block_on(
                state
                    .proxy_service
                    .update_live_backup_from_provider(AppType::Codex.as_str(), &provider),
            )
            .map_err(AppError::Message)
        } else {
            live::write_live_with_common_config(state.db.as_ref(), &AppType::Codex, &provider)
        };

        if let Err(error) = write_result {
            let setting_restore = state
                .db
                .restore_codex_default_model_setting(previous_setting.as_deref());
            let live_restore = Self::restore_common_config_live_transaction(
                state,
                &AppType::Codex,
                &transaction_snapshot,
            );
            return match (setting_restore, live_restore) {
                (Ok(()), Ok(())) => Err(error),
                (setting, live) => Err(AppError::Message(format!(
                    "Codex default model update failed and rollback was incomplete: {error}; settings={setting:?}; live={live:?}"
                ))),
            };
        }

        Ok(normalized)
    }

    fn supports_common_config_profiles(app_type: &AppType) -> bool {
        matches!(app_type, AppType::Claude | AppType::Codex | AppType::Gemini)
    }

    fn empty_common_config_profile_content(app_type: &AppType) -> Result<&'static str, AppError> {
        match app_type {
            AppType::Claude | AppType::Gemini => Ok("{}"),
            AppType::Codex => Ok(""),
            _ => Err(AppError::InvalidInput(
                "Common-config profiles are not available for this application".to_string(),
            )),
        }
    }

    fn normalize_provider_if_claude(app_type: &AppType, provider: &mut Provider) {
        if matches!(app_type, AppType::Claude) {
            let mut v = provider.settings_config.clone();
            if normalize_claude_models_in_value(&mut v) {
                provider.settings_config = v;
            }
        }
    }

    /// Check whether a provider exists in live config, tolerating parse errors
    /// only for providers that are explicitly marked as DB-only.
    fn check_live_config_exists(
        app_type: &AppType,
        provider_id: &str,
        live_config_managed: Option<bool>,
    ) -> Result<bool, AppError> {
        if live_config_managed == Some(false) {
            Ok(provider_exists_in_live_config(app_type, provider_id).unwrap_or(false))
        } else {
            provider_exists_in_live_config(app_type, provider_id)
        }
    }

    fn provider_live_config_managed(provider: &Provider) -> Option<bool> {
        provider
            .meta
            .as_ref()
            .and_then(|meta| meta.live_config_managed)
    }

    fn set_provider_live_config_managed(provider: &mut Provider, managed: bool) {
        provider
            .meta
            .get_or_insert_with(Default::default)
            .live_config_managed = Some(managed);
    }

    fn validate_common_config_profile_reference(
        state: &AppState,
        app_type: &AppType,
        provider: &Provider,
    ) -> Result<(), AppError> {
        let Some(profile_id) = provider
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref())
        else {
            return Ok(());
        };
        if !Self::supports_common_config_profiles(app_type)
            || state
                .db
                .get_common_config_profile(app_type.as_str(), profile_id)?
                .is_none()
        {
            return Err(AppError::InvalidInput(
                "Common-config profile does not exist for this application".to_string(),
            ));
        }
        Ok(())
    }

    fn common_config_profile_id(provider: &Provider) -> Option<&str> {
        provider
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref())
    }

    /// 043:无 profile 的供应商,若旧存储配置里残留通用内容,提升为自建档案并改引用。
    ///
    /// 前端 042 起保存提交的是路由-only 配置;旧数据快照里的通用内容(模型、MCP、审批等)
    /// 若不抢救会丢失。此函数从现有供应商存储中按各 app 的结构解包并拆分,取通用部分,
    /// 建档案并把 `common_config_profile_id` 指向它。仅当供应商当前无 profile 且旧存储确有
    /// 通用内容时触发;只改 Lite DB,不写 Harness。
    fn promote_legacy_common_to_profile_if_needed(
        state: &AppState,
        app_type: &AppType,
        existing_provider: Option<&Provider>,
        provider: &mut Provider,
    ) -> Result<(), AppError> {
        if !Self::supports_common_config_profiles(app_type) {
            return Ok(());
        }
        // 已有 profile 的不需要提升
        if Self::common_config_profile_id(provider).is_some() {
            return Ok(());
        }
        let Some(existing) = existing_provider else {
            return Ok(());
        };
        // existing 已有档案引用时,这是 detach/switch 场景(有明确语义),不提升
        if Self::common_config_profile_id(existing).is_some() {
            return Ok(());
        }

        // current 供应商在代理接管激活时不提升:档案引用变化会改写 live,
        // 与接管事务冲突(接管场景由迁移/切换流程负责,不在这里抢救)。
        let is_current =
            crate::settings::get_effective_current_provider(state.db.as_ref(), app_type)?
                .as_deref()
                == Some(existing.id.as_str());
        if is_current {
            let takeover_enabled =
                futures::executor::block_on(state.db.get_proxy_config_for_app(app_type.as_str()))
                    .map(|config| config.enabled)
                    .unwrap_or(false);
            let live_taken_over = state
                .proxy_service
                .detect_takeover_in_live_config_for_app(app_type);
            if takeover_enabled || live_taken_over {
                return Ok(());
            }
        }

        // 按各 app 结构解包存储配置,得到可拆分的完整文本
        let storage_text: Option<String> = match app_type {
            AppType::Codex => existing
                .settings_config
                .get("config")
                .and_then(Value::as_str)
                .map(str::to_string),
            AppType::Claude => serde_json::to_string(&existing.settings_config).ok(),
            AppType::Gemini => serde_json::to_string(&existing.settings_config).ok(),
            _ => None,
        };
        let Some(text) = storage_text else {
            return Ok(());
        };
        if text.trim().is_empty() {
            return Ok(());
        }

        let split = match crate::layered_config::split_config_text(app_type, &text) {
            Ok(split) => split,
            Err(_) => return Ok(()), // 旧数据无法解析时跳过提升,不阻塞保存
        };
        if split.common_text.trim().is_empty() {
            return Ok(());
        }

        let profile = state
            .db
            .create_common_config_profile(app_type.as_str(), &split.common_text)?;
        let meta = provider.meta.get_or_insert_with(Default::default);
        meta.common_config_profile_id = Some(profile.id);
        // 存储配置本身由调用方后续写入路由-only;此处只建档案 + 改引用
        Ok(())
    }

    fn provider_with_materialized_effective_settings(
        provider: &Provider,
        effective_settings: Value,
    ) -> Provider {
        let mut effective_provider = provider.clone();
        effective_provider.settings_config = effective_settings;
        let meta = effective_provider.meta.get_or_insert_with(Default::default);
        meta.common_config_profile_id = None;
        meta.common_config_enabled = Some(false);
        effective_provider
    }

    fn restore_common_config_live_transaction(
        state: &AppState,
        app_type: &AppType,
        snapshot: &CommonConfigLiveTransactionSnapshot,
    ) -> Result<(), AppError> {
        let live_result = snapshot.live.restore();
        let backup_result = snapshot.proxy_backup.as_ref().map_or(Ok(()), |backup| {
            futures::executor::block_on(
                state
                    .db
                    .save_live_backup(app_type.as_str(), backup.as_str()),
            )
        });
        match (live_result, backup_result) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(live_error), Ok(())) => Err(live_error),
            (Ok(()), Err(backup_error)) => Err(backup_error),
            (Err(live_error), Err(backup_error)) => Err(AppError::Message(format!(
                "Live and proxy backup rollback failed: {live_error}; {backup_error}"
            ))),
        }
    }

    fn write_common_config_live_transaction(
        state: &AppState,
        app_type: &AppType,
        provider: &Provider,
        effective_settings: Value,
    ) -> Result<CommonConfigLiveTransactionSnapshot, AppError> {
        let live_snapshot = live::LiveSnapshot::capture(app_type)?;
        let proxy_config =
            futures::executor::block_on(state.db.get_proxy_config_for_app(app_type.as_str()))?;
        let existing_backup =
            futures::executor::block_on(state.db.get_live_backup(app_type.as_str()))?;
        let owns_proxy_takeover = proxy_config.enabled
            && existing_backup.is_some()
            && state
                .proxy_service
                .detect_takeover_in_live_config_for_app(app_type);
        if proxy_config.enabled && !owns_proxy_takeover {
            futures::executor::block_on(
                state
                    .proxy_service
                    .clear_takeover_state_for_app(app_type.as_str()),
            )
            .map_err(AppError::Message)?;
            return Err(AppError::Message(format!(
                "{} proxy takeover ownership was lost; disable the foreign proxy before saving",
                app_type.as_str()
            )));
        }
        let proxy_backup = if owns_proxy_takeover {
            existing_backup.map(|backup| backup.original_config)
        } else {
            None
        };
        let snapshot = CommonConfigLiveTransactionSnapshot {
            live: live_snapshot,
            proxy_backup,
        };
        let effective_settings = live::apply_global_defaults_to_effective_settings(
            state.db.as_ref(),
            app_type,
            effective_settings,
        )?;
        let effective_provider =
            Self::provider_with_materialized_effective_settings(provider, effective_settings);

        let write_result = if owns_proxy_takeover && app_type == &AppType::Claude {
            futures::executor::block_on(
                state
                    .proxy_service
                    .update_live_backup_from_provider(app_type.as_str(), &effective_provider),
            )
            .and_then(|()| {
                futures::executor::block_on(
                    state
                        .proxy_service
                        .sync_claude_live_from_provider_while_proxy_active(&effective_provider),
                )
            })
            .map_err(AppError::Message)
        } else {
            live::write_live_snapshot(app_type, &effective_provider)
        };

        if let Err(error) = write_result {
            return match Self::restore_common_config_live_transaction(state, app_type, &snapshot) {
                Ok(()) => Err(error),
                Err(rollback_error) => Err(AppError::Message(format!(
                    "Common-config live write failed and rollback failed: {error}; {rollback_error}"
                ))),
            };
        }
        Ok(snapshot)
    }

    fn save_provider_with_changed_common_config_profile(
        state: &AppState,
        app_type: &AppType,
        existing_provider: &Provider,
        mut provider: Provider,
    ) -> Result<Provider, AppError> {
        let previous_profile_id = Self::common_config_profile_id(existing_provider);
        let next_profile_id = Self::common_config_profile_id(&provider);
        let effective_settings = if let Some(profile_id) = next_profile_id {
            let profile = state
                .db
                .get_common_config_profile(app_type.as_str(), profile_id)?
                .ok_or_else(|| {
                    AppError::InvalidInput(
                        "Common-config profile does not exist for this application".to_string(),
                    )
                })?;
            live::build_effective_settings_with_profile_content(
                app_type,
                &provider,
                &profile.content,
            )?
        } else if let Some(profile_id) = previous_profile_id {
            let profile = state
                .db
                .get_common_config_profile(app_type.as_str(), profile_id)?
                .ok_or_else(|| {
                    AppError::InvalidInput(
                        "Common-config profile does not exist for this application".to_string(),
                    )
                })?;
            live::build_effective_settings_with_profile_content(
                app_type,
                &provider,
                &profile.content,
            )?
        } else {
            provider.settings_config.clone()
        };

        if next_profile_id.is_none() {
            provider.settings_config = effective_settings.clone();
        }
        provider
            .meta
            .get_or_insert_with(Default::default)
            .common_config_enabled = Some(false);
        Self::validate_provider_settings(app_type, &provider)?;

        let is_current = crate::settings::get_effective_current_provider(&state.db, app_type)?
            .as_deref()
            == Some(provider.id.as_str());
        if !is_current {
            state.db.save_provider(app_type.as_str(), &provider)?;
            return Ok(provider);
        }

        let live_snapshot = Self::write_common_config_live_transaction(
            state,
            app_type,
            &provider,
            effective_settings,
        )?;
        #[cfg(feature = "test-hooks")]
        let injected_failure = common_config::inject_common_config_transaction_fault(
            CommonConfigTransactionFault::AfterLiveWrite,
        );
        #[cfg(not(feature = "test-hooks"))]
        let injected_failure = common_config::inject_common_config_transaction_fault();
        if let Err(error) = injected_failure {
            return match Self::restore_common_config_live_transaction(
                state,
                app_type,
                &live_snapshot,
            ) {
                Ok(()) => Err(error),
                Err(rollback_error) => Err(AppError::Message(format!(
                    "Common-config profile reference save failed and live rollback failed: {error}; {rollback_error}"
                ))),
            };
        }

        match state.db.save_provider(app_type.as_str(), &provider) {
            Ok(()) => Ok(provider),
            Err(error) => match Self::restore_common_config_live_transaction(
                state,
                app_type,
                &live_snapshot,
            ) {
                Ok(()) => Err(error),
                Err(rollback_error) => Err(AppError::Message(format!(
                    "Common-config profile reference save failed and live rollback failed: {error}; {rollback_error}"
                ))),
            },
        }
    }

    /// List all providers for an app type
    pub fn list(
        state: &AppState,
        app_type: AppType,
    ) -> Result<IndexMap<String, Provider>, AppError> {
        let mut providers = state.db.get_all_providers(app_type.as_str())?;
        // Codex 顶层路由字段归位:打开供应商时静默修复损坏数据(幂等,只改 Lite DB,不写 Harness)。
        if matches!(app_type, AppType::Codex) {
            let mut backfilled_any = false;
            for provider in providers.values_mut() {
                let Some(config_text) = provider
                    .settings_config
                    .get("config")
                    .and_then(Value::as_str)
                else {
                    continue;
                };
                let backfilled = backfill_codex_top_level_route_fields(config_text);
                if backfilled != config_text {
                    if let Some(object) = provider.settings_config.as_object_mut() {
                        object.insert("config".to_string(), Value::String(backfilled));
                    }
                    backfilled_any = true;
                }
            }
            if backfilled_any {
                for provider in providers.values() {
                    state.db.save_provider(app_type.as_str(), provider)?;
                }
            }
        }
        Ok(providers)
    }

    pub fn list_common_config_profiles(
        state: &AppState,
        app_type: AppType,
    ) -> Result<Vec<crate::provider::CommonConfigProfile>, AppError> {
        state.db.list_common_config_profiles(app_type.as_str())
    }

    pub fn create_common_config_profile(
        state: &AppState,
        app_type: AppType,
    ) -> Result<crate::provider::CommonConfigProfile, AppError> {
        let content = Self::empty_common_config_profile_content(&app_type)?;
        state
            .db
            .create_common_config_profile(app_type.as_str(), content)
    }

    pub fn get_new_provider_common_config_policy(
        state: &AppState,
    ) -> Result<NewProviderCommonConfigPolicy, AppError> {
        state.db.get_new_provider_common_config_policy()
    }

    pub fn save_new_provider_common_config_policy(
        state: &AppState,
        policy: NewProviderCommonConfigPolicy,
    ) -> Result<NewProviderCommonConfigPolicy, AppError> {
        for app_type in [AppType::Claude, AppType::Codex, AppType::Gemini] {
            let profile_id = policy
                .profile_id(&app_type)
                .expect("profile applications have a policy selector");
            if state
                .db
                .get_common_config_profile(app_type.as_str(), profile_id)?
                .is_none()
            {
                return Err(AppError::InvalidInput(format!(
                    "Common-config profile does not exist for {}",
                    app_type.as_str()
                )));
            }
        }
        state.db.save_new_provider_common_config_policy(&policy)?;
        Ok(policy)
    }

    pub fn apply_new_provider_common_config_policy(
        state: &AppState,
        app_type: AppType,
        provider: &mut Provider,
    ) -> Result<(), AppError> {
        if !Self::supports_common_config_profiles(&app_type) {
            return Ok(());
        }
        let policy = state.db.get_new_provider_common_config_policy()?;
        let profile_id = policy.enabled.then(|| {
            policy
                .profile_id(&app_type)
                .expect("profile applications have a policy selector")
                .to_string()
        });
        provider
            .meta
            .get_or_insert_with(Default::default)
            .common_config_profile_id = profile_id;
        Self::validate_common_config_profile_reference(state, &app_type, provider)
    }

    pub fn save_common_config_profile(
        state: &AppState,
        app_type: AppType,
        id: &str,
        name: &str,
        content: &str,
    ) -> Result<crate::provider::CommonConfigProfile, AppError> {
        if !Self::supports_common_config_profiles(&app_type) {
            return Err(AppError::InvalidInput(
                "Common-config profiles are not available for this application".to_string(),
            ));
        }

        // 先取出档案以确定 kind
        let Some(profile) = state.db.get_common_config_profile(app_type.as_str(), id)? else {
            return Err(AppError::InvalidInput(
                "Common-config profile does not exist".to_string(),
            ));
        };
        let kind = profile.kind.as_str();

        validate_common_config_profile_content_with_kind(&app_type, content, kind)?;

        // `default` 不是镜像快照,是磁盘实时视图。直接写磁盘的通用部分,
        // 保存后的回读由 list_profiles_with_live_default 从磁盘重渲染,
        // 不再在 DB 中落一个会被面板覆盖的影子内容。
        if profile.is_default {
            if name != profile.name {
                return Err(AppError::InvalidInput(
                    "default 档案名称固定，不可重命名".to_string(),
                ));
            }
            let value = crate::common_config_templates::parse_config_text(&app_type, content)
                .map_err(|error| AppError::InvalidInput(error.to_string()))?;
            if kind == "provider" {
                crate::layered_config::save_live_provider_common_config(&app_type, &value)
                    .map_err(|error| AppError::Message(error.to_string()))?;
            } else {
                crate::layered_config::save_live_common_config(&app_type, &value)
                    .map_err(|error| AppError::Message(error.to_string()))?;
            }
            return crate::common_config_templates::default_profile_live_view(&app_type, &profile)
                .map_err(|error| AppError::Message(error.to_string()));
        }

        // 服务商档案（非 default）：只更新 DB，不写磁盘；切换/保存时合并。
        if kind == "provider" {
            return state
                .db
                .update_common_config_profile(app_type.as_str(), id, name, content);
        }

        let current_provider =
            crate::settings::get_effective_current_provider(&state.db, &app_type)?
                .map(|current_id| state.db.get_provider_by_id(&current_id, app_type.as_str()))
                .transpose()?
                .flatten()
                .filter(|provider| {
                    provider
                        .meta
                        .as_ref()
                        .and_then(|meta| meta.common_config_profile_id.as_deref())
                        == Some(id)
                });

        let Some(mut effective_provider) = current_provider else {
            return state
                .db
                .update_common_config_profile(app_type.as_str(), id, name, content);
        };

        effective_provider.settings_config = live::build_effective_settings_with_profile_content(
            &app_type,
            &effective_provider,
            content,
        )?;
        let live_snapshot = Self::write_common_config_live_transaction(
            state,
            &app_type,
            &effective_provider,
            effective_provider.settings_config.clone(),
        )?;
        #[cfg(feature = "test-hooks")]
        let injected_failure = common_config::inject_common_config_transaction_fault(
            CommonConfigTransactionFault::AfterLiveWrite,
        );
        #[cfg(not(feature = "test-hooks"))]
        let injected_failure = common_config::inject_common_config_transaction_fault();
        if let Err(error) = injected_failure {
            return match Self::restore_common_config_live_transaction(
                state,
                &app_type,
                &live_snapshot,
            ) {
                Ok(()) => Err(error),
                Err(rollback_error) => Err(AppError::Message(format!(
                    "Common-config profile save failed and live rollback failed: {error}; {rollback_error}"
                ))),
            };
        }

        match state
            .db
            .update_common_config_profile(app_type.as_str(), id, name, content)
        {
            Ok(profile) => Ok(profile),
            Err(error) => match Self::restore_common_config_live_transaction(
                state,
                &app_type,
                &live_snapshot,
            ) {
                Ok(()) => Err(error),
                Err(rollback_error) => Err(AppError::Message(format!(
                    "Common-config profile save failed and live rollback failed: {error}; {rollback_error}"
                ))),
            },
        }
    }

    pub fn delete_common_config_profile(
        state: &AppState,
        app_type: AppType,
        id: &str,
    ) -> Result<(), AppError> {
        if !Self::supports_common_config_profiles(&app_type) {
            return Err(AppError::InvalidInput(
                "Common-config profiles are not available for this application".to_string(),
            ));
        }
        state.db.delete_common_config_profile(app_type.as_str(), id)
    }

    pub fn set_provider_common_config_profile(
        state: &AppState,
        app_type: AppType,
        provider_id: &str,
        profile_id: Option<&str>,
    ) -> Result<Provider, AppError> {
        if !Self::supports_common_config_profiles(&app_type) {
            return Err(AppError::InvalidInput(
                "Common-config profiles are not available for this application".to_string(),
            ));
        }
        let existing_provider = state
            .db
            .get_provider_by_id(provider_id, app_type.as_str())?
            .ok_or_else(|| AppError::InvalidInput("Provider does not exist".to_string()))?;
        let current_profile_id = Self::common_config_profile_id(&existing_provider);
        if current_profile_id == profile_id {
            return Ok(existing_provider);
        }

        let mut provider = existing_provider.clone();
        let meta = provider.meta.get_or_insert_with(Default::default);
        meta.common_config_profile_id = profile_id.map(str::to_string);
        Self::validate_common_config_profile_reference(state, &app_type, &provider)?;
        Self::save_provider_with_changed_common_config_profile(
            state,
            &app_type,
            &existing_provider,
            provider,
        )
    }

    /// Get current provider ID
    ///
    /// 使用有效的当前供应商 ID（验证过存在性）。
    /// 优先从本地 settings 读取，验证后 fallback 到数据库的 is_current 字段。
    /// 这确保了云同步场景下多设备可以独立选择供应商，且返回的 ID 一定有效。
    ///
    /// 对于累加模式应用（OpenCode, OpenClaw），不存在"当前供应商"概念，直接返回空字符串。
    pub fn current(state: &AppState, app_type: AppType) -> Result<String, AppError> {
        // Additive mode apps have no "current" provider concept
        if app_type.is_additive_mode() {
            return Ok(String::new());
        }
        crate::settings::get_effective_current_provider(&state.db, &app_type)
            .map(|opt| opt.unwrap_or_default())
    }

    /// Add a new provider
    pub fn add(
        state: &AppState,
        app_type: AppType,
        provider: Provider,
        add_to_live: bool,
    ) -> Result<bool, AppError> {
        let mut provider = provider;
        // Normalize Claude model keys
        Self::normalize_provider_if_claude(&app_type, &mut provider);
        Self::validate_provider_settings(&app_type, &provider)?;
        Self::validate_common_config_profile_reference(state, &app_type, &provider)?;
        normalize_provider_common_config_for_storage(state.db.as_ref(), &app_type, &mut provider)?;
        if app_type.is_additive_mode() {
            Self::set_provider_live_config_managed(&mut provider, add_to_live);
        }

        // Save to database
        state.db.save_provider(app_type.as_str(), &provider)?;

        // Additive mode apps (OpenCode, OpenClaw): optionally write to live config.
        if app_type.is_additive_mode() {
            // OMO / OMO Slim providers use exclusive mode and write to dedicated config file.
            if matches!(app_type, AppType::OpenCode)
                && matches!(provider.category.as_deref(), Some("omo") | Some("omo-slim"))
            {
                // Do not auto-enable newly added OMO / OMO Slim providers.
                // Users must explicitly switch/apply an OMO provider to activate it.
                return Ok(true);
            }
            if !add_to_live {
                return Ok(true);
            }
            write_live_with_common_config(state.db.as_ref(), &app_type, &provider)?;
            return Ok(true);
        }

        // For other apps: Check if sync is needed (if this is current provider, or no current provider)
        let current = state.db.get_current_provider(app_type.as_str())?;
        if current.is_none() {
            // No current provider, set as current and sync
            state
                .db
                .set_current_provider(app_type.as_str(), &provider.id)?;
            write_live_with_common_config(state.db.as_ref(), &app_type, &provider)?;
        }

        Ok(true)
    }

    /// Update a provider
    pub fn update(
        state: &AppState,
        app_type: AppType,
        original_id: Option<&str>,
        provider: Provider,
    ) -> Result<bool, AppError> {
        let mut provider = provider;
        let original_id = original_id.unwrap_or(provider.id.as_str()).to_string();
        let provider_id_changed = original_id != provider.id;
        let existing_provider = state
            .db
            .get_provider_by_id(&original_id, app_type.as_str())?;
        // Normalize Claude model keys
        Self::normalize_provider_if_claude(&app_type, &mut provider);
        Self::validate_provider_settings(&app_type, &provider)?;
        Self::validate_common_config_profile_reference(state, &app_type, &provider)?;
        normalize_provider_common_config_for_storage(state.db.as_ref(), &app_type, &mut provider)?;
        Self::promote_legacy_common_to_profile_if_needed(
            state,
            &app_type,
            existing_provider.as_ref(),
            &mut provider,
        )?;

        if !provider_id_changed && Self::supports_common_config_profiles(&app_type) {
            if let Some(existing_provider) = existing_provider.as_ref() {
                if Self::common_config_profile_id(existing_provider)
                    != Self::common_config_profile_id(&provider)
                {
                    Self::save_provider_with_changed_common_config_profile(
                        state,
                        &app_type,
                        existing_provider,
                        provider,
                    )?;
                    return Ok(true);
                }
            }
        }

        if provider_id_changed {
            if !app_type.is_additive_mode() {
                return Err(AppError::Message(
                    "Only additive-mode providers support changing provider key".to_string(),
                ));
            }

            let Some(existing_provider) = existing_provider else {
                return Err(AppError::Message(format!(
                    "Original provider '{}' does not exist in app '{}'",
                    original_id,
                    app_type.as_str()
                )));
            };

            // OMO / OMO Slim providers are activated via a dedicated current-state mechanism
            // (set_omo_provider_current) that is NOT captured by provider_exists_in_live_config,
            // which only checks opencode.json. A rename would orphan that current-state marker
            // and silently break subsequent OMO file syncs. Block it unconditionally.
            if matches!(app_type, AppType::OpenCode)
                && matches!(
                    existing_provider.category.as_deref(),
                    Some("omo") | Some("omo-slim")
                )
            {
                return Err(AppError::Message(
                    "Provider key cannot be changed for OMO/OMO Slim providers".to_string(),
                ));
            }

            let original_in_live = Self::check_live_config_exists(
                &app_type,
                &original_id,
                Self::provider_live_config_managed(&existing_provider),
            )?;
            if original_in_live {
                return Err(AppError::Message(
                    "Provider key cannot be changed after the provider has been added to the app config"
                        .to_string(),
                ));
            }

            let next_id_in_live = Self::check_live_config_exists(
                &app_type,
                &provider.id,
                Self::provider_live_config_managed(&existing_provider),
            )?;
            if state
                .db
                .get_provider_by_id(&provider.id, app_type.as_str())?
                .is_some()
                || next_id_in_live
            {
                return Err(AppError::Message(format!(
                    "Provider '{}' already exists in app '{}'",
                    provider.id,
                    app_type.as_str()
                )));
            }

            Self::set_provider_live_config_managed(&mut provider, false);
            state.db.save_provider(app_type.as_str(), &provider)?;
            state.db.delete_provider(app_type.as_str(), &original_id)?;

            if crate::settings::get_current_provider(&app_type).as_deref() == Some(&original_id) {
                crate::settings::set_current_provider(&app_type, Some(provider.id.as_str()))?;
            }

            return Ok(true);
        }

        // Additive mode apps (OpenCode, OpenClaw): only sync to live when the provider
        // already exists in live config. Editing a DB-only provider must not auto-add it.
        if app_type.is_additive_mode() {
            let omo_variant = if matches!(app_type, AppType::OpenCode) {
                match provider.category.as_deref() {
                    Some("omo") => Some(&crate::services::omo::STANDARD),
                    Some("omo-slim") => Some(&crate::services::omo::SLIM),
                    _ => None,
                }
            } else {
                None
            };
            if let Some(variant) = omo_variant {
                let is_current = state.db.is_omo_provider_current(
                    app_type.as_str(),
                    &provider.id,
                    variant.category,
                )?;
                if is_current {
                    crate::services::OmoService::write_provider_config_to_file(&provider, variant)?;
                }
                if let Err(err) = state.db.save_provider(app_type.as_str(), &provider) {
                    if is_current {
                        if let Err(rollback_err) =
                            crate::services::OmoService::write_config_to_file(state, variant)
                        {
                            log::warn!(
                                "Failed to roll back {} config after DB save error: {}",
                                variant.label,
                                rollback_err
                            );
                        }
                    }
                    return Err(err);
                }
                return Ok(true);
            }
            let live_config_managed = Self::check_live_config_exists(
                &app_type,
                &provider.id,
                Self::provider_live_config_managed(&provider).or_else(|| {
                    existing_provider
                        .as_ref()
                        .and_then(Self::provider_live_config_managed)
                }),
            )?;
            Self::set_provider_live_config_managed(&mut provider, live_config_managed);

            // Save to database after live-config presence is resolved so parse errors
            // do not report failure after already mutating DB state.
            state.db.save_provider(app_type.as_str(), &provider)?;

            if !live_config_managed {
                return Ok(true);
            }
            write_live_with_common_config(state.db.as_ref(), &app_type, &provider)?;
            return Ok(true);
        }

        // Save to database
        state.db.save_provider(app_type.as_str(), &provider)?;

        // For other apps: Check if this is current provider (use effective current, not just DB)
        let effective_current =
            crate::settings::get_effective_current_provider(&state.db, &app_type)?;
        let is_current = effective_current.as_deref() == Some(provider.id.as_str());

        if is_current {
            // 如果 Claude 代理接管处于激活状态，并且代理服务正在运行：
            // - 不直接走普通 Live 写入逻辑
            // - 改为更新 Live 备份，并在 Claude 下同步代理安全的 Live 配置
            let has_live_backup =
                futures::executor::block_on(state.db.get_live_backup(app_type.as_str()))
                    .ok()
                    .flatten()
                    .is_some();
            let takeover_enabled =
                futures::executor::block_on(state.db.get_proxy_config_for_app(app_type.as_str()))
                    .map(|config| config.enabled)
                    .unwrap_or(false);
            let is_proxy_running = futures::executor::block_on(state.proxy_service.is_running());
            let live_taken_over = state
                .proxy_service
                .detect_takeover_in_live_config_for_app(&app_type);
            if takeover_enabled && !live_taken_over {
                futures::executor::block_on(
                    state
                        .proxy_service
                        .clear_takeover_state_for_app(app_type.as_str()),
                )
                .map_err(AppError::Message)?;
                return Err(AppError::Message(format!(
                    "{} proxy takeover ownership was lost; disable the foreign proxy before saving",
                    app_type.as_str()
                )));
            }
            let should_sync_via_proxy = is_proxy_running && (has_live_backup || live_taken_over);

            if should_sync_via_proxy {
                futures::executor::block_on(
                    state
                        .proxy_service
                        .update_live_backup_from_provider(app_type.as_str(), &provider),
                )
                .map_err(|e| AppError::Message(format!("更新 Live 备份失败: {e}")))?;

                if matches!(app_type, AppType::Claude) {
                    futures::executor::block_on(
                        state
                            .proxy_service
                            .sync_claude_live_from_provider_while_proxy_active(&provider),
                    )
                    .map_err(|e| AppError::Message(format!("同步 Claude Live 配置失败: {e}")))?;
                }
            } else {
                write_live_with_common_config(state.db.as_ref(), &app_type, &provider)?;
                // Sync MCP
                McpService::sync_all_enabled(state)?;
            }
        }

        Ok(true)
    }

    /// Delete a provider
    ///
    /// 同时检查本地 settings 和数据库的当前供应商，防止删除任一端正在使用的供应商。
    /// 对于累加模式应用（OpenCode, OpenClaw），可以随时删除任意供应商，同时从 live 配置中移除。
    pub fn delete(state: &AppState, app_type: AppType, id: &str) -> Result<(), AppError> {
        // Additive mode apps - no current provider concept
        if app_type.is_additive_mode() {
            // Single DB read shared across all additive-mode sub-paths below.
            let existing = state.db.get_provider_by_id(id, app_type.as_str())?;

            if matches!(app_type, AppType::OpenCode) {
                let provider_category = existing.as_ref().and_then(|p| p.category.clone());
                let omo_variant = match provider_category.as_deref() {
                    Some("omo") => Some(&crate::services::omo::STANDARD),
                    Some("omo-slim") => Some(&crate::services::omo::SLIM),
                    _ => None,
                };
                if let Some(variant) = omo_variant {
                    let was_current = state.db.is_omo_provider_current(
                        app_type.as_str(),
                        id,
                        variant.category,
                    )?;
                    state.db.delete_provider(app_type.as_str(), id)?;
                    if was_current {
                        crate::services::OmoService::delete_config_file(variant)?;
                    }
                    return Ok(());
                }
            }

            // Non-OMO path for both OpenCode and OpenClaw:
            // remove from live first (atomicity), then DB.
            //
            // Use check_live_config_exists rather than trusting the flag alone: the flag
            // can be stale (Some(false) for a provider that was written to live before the
            // live_config_managed flip was introduced). check_live_config_exists reads the
            // actual file when the flag is Some(false), so it handles historical data correctly.
            let live_managed = existing
                .as_ref()
                .and_then(Self::provider_live_config_managed);
            if Self::check_live_config_exists(&app_type, id, live_managed)? {
                match app_type {
                    AppType::OpenCode => remove_opencode_provider_from_live(id)?,
                    AppType::OpenClaw => remove_openclaw_provider_from_live(id)?,
                    AppType::Hermes => remove_hermes_provider_from_live(id)?,
                    _ => {}
                }
            }
            state.db.delete_provider(app_type.as_str(), id)?;
            return Ok(());
        }

        // For other apps: Check both local settings and database
        let local_current = crate::settings::get_current_provider(&app_type);
        let db_current = state.db.get_current_provider(app_type.as_str())?;

        if local_current.as_deref() == Some(id) || db_current.as_deref() == Some(id) {
            return Err(AppError::Message(
                "无法删除当前正在使用的供应商".to_string(),
            ));
        }

        state.db.delete_provider(app_type.as_str(), id)
    }

    /// Remove provider from live config only (for additive mode apps like OpenCode, OpenClaw)
    ///
    /// Does NOT delete from database - provider remains in the list.
    /// This is used when user wants to "remove" a provider from active config
    /// but keep it available for future use.
    pub fn remove_from_live_config(
        state: &AppState,
        app_type: AppType,
        id: &str,
    ) -> Result<(), AppError> {
        match app_type {
            AppType::OpenCode => {
                let provider_category = state
                    .db
                    .get_provider_by_id(id, app_type.as_str())?
                    .and_then(|p| p.category);

                let omo_variant = match provider_category.as_deref() {
                    Some("omo") => Some(&crate::services::omo::STANDARD),
                    Some("omo-slim") => Some(&crate::services::omo::SLIM),
                    _ => None,
                };
                if let Some(variant) = omo_variant {
                    state
                        .db
                        .clear_omo_provider_current(app_type.as_str(), id, variant.category)?;
                    let still_has_current = state
                        .db
                        .get_current_omo_provider("opencode", variant.category)?
                        .is_some();
                    if still_has_current {
                        crate::services::OmoService::write_config_to_file(state, variant)?;
                    } else {
                        crate::services::OmoService::delete_config_file(variant)?;
                    }
                } else {
                    remove_opencode_provider_from_live(id)?;
                }
            }
            AppType::OpenClaw => {
                remove_openclaw_provider_from_live(id)?;
            }
            AppType::Hermes => {
                remove_hermes_provider_from_live(id)?;
            }
            _ => {
                return Err(AppError::Message(format!(
                    "App {} does not support remove from live config",
                    app_type.as_str()
                )));
            }
        }

        if let Some(mut provider) = state.db.get_provider_by_id(id, app_type.as_str())? {
            Self::set_provider_live_config_managed(&mut provider, false);
            state.db.save_provider(app_type.as_str(), &provider)?;
        }

        Ok(())
    }

    /// Switch to a provider
    ///
    /// Switch flow:
    /// 1. Validate target provider exists
    /// 2. Check if proxy takeover mode is active AND proxy server is running
    /// 3. If takeover mode active: hot-switch proxy target only (no Live config write)
    /// 4. If normal mode:
    ///    a. **Backfill mechanism**: Backfill current live config to current provider
    ///    b. Update local settings current_provider_xxx (device-level)
    ///    c. Update database is_current (as default for new devices)
    ///    d. Write target provider config to live files
    ///    e. Sync MCP configuration
    pub fn switch(state: &AppState, app_type: AppType, id: &str) -> Result<SwitchResult, AppError> {
        // Check if provider exists
        let providers = state.db.get_all_providers(app_type.as_str())?;
        let _provider = providers
            .get(id)
            .ok_or_else(|| AppError::Message(format!("供应商 {id} 不存在")))?;

        // OMO providers are switched through their own exclusive path.
        if matches!(app_type, AppType::OpenCode) && _provider.category.as_deref() == Some("omo") {
            return Self::switch_normal(state, app_type, id, &providers);
        }

        // OMO Slim providers are switched through their own exclusive path.
        if matches!(app_type, AppType::OpenCode)
            && _provider.category.as_deref() == Some("omo-slim")
        {
            return Self::switch_normal(state, app_type, id, &providers);
        }

        if matches!(app_type, AppType::ClaudeDesktop) {
            return Self::switch_normal(state, app_type, id, &providers);
        }

        // Check if proxy takeover mode is active AND proxy server is actually running
        // Both conditions must be true to use hot-switch mode
        // Use blocking wait since this is a sync function
        let is_app_taken_over =
            futures::executor::block_on(state.db.get_live_backup(app_type.as_str()))
                .ok()
                .flatten()
                .is_some();
        let takeover_enabled =
            futures::executor::block_on(state.db.get_proxy_config_for_app(app_type.as_str()))
                .map(|config| config.enabled)
                .unwrap_or(false);
        let is_proxy_running = futures::executor::block_on(state.proxy_service.is_running());
        let live_taken_over = state
            .proxy_service
            .detect_takeover_in_live_config_for_app(&app_type);

        // Hot-switch only when BOTH: this app is taken over AND proxy server is actually running
        let should_hot_switch =
            (takeover_enabled || is_app_taken_over || live_taken_over) && is_proxy_running;

        // Block switching to official providers when proxy takeover is active.
        // Using a proxy with official APIs (Anthropic/OpenAI/Google) may cause account bans.
        if should_hot_switch && _provider.category.as_deref() == Some("official") {
            return Err(AppError::localized(
                "switch.official_blocked_by_proxy",
                "代理接管模式下不能切换到官方供应商，使用代理访问官方 API 可能导致账号被封禁。请先关闭代理接管，或选择第三方供应商。",
                "Cannot switch to official provider while proxy takeover is active. Using proxy with official APIs may cause account bans.",
            ));
        }

        if should_hot_switch {
            // Proxy takeover mode: hot-switch only, don't write Live config
            log::info!(
                "代理接管模式：热切换 {} 的目标供应商为 {}",
                app_type.as_str(),
                id
            );

            futures::executor::block_on(
                state
                    .proxy_service
                    .hot_switch_provider(app_type.as_str(), id),
            )
            .map_err(|e| AppError::Message(format!("热切换失败: {e}")))?;

            // Note: No Live config write, no MCP sync
            // The proxy server will route requests to the new provider via is_current
            return Ok(SwitchResult::default());
        }

        // Normal mode: full switch with Live config write
        Self::switch_normal(state, app_type, id, &providers)
    }

    /// Normal switch flow (non-proxy mode)
    fn switch_normal(
        state: &AppState,
        app_type: AppType,
        id: &str,
        providers: &indexmap::IndexMap<String, Provider>,
    ) -> Result<SwitchResult, AppError> {
        let provider = providers
            .get(id)
            .ok_or_else(|| AppError::Message(format!("供应商 {id} 不存在")))?;

        // OMO ↔ OMO Slim are mutually exclusive; activating one removes the other's config file.
        if matches!(app_type, AppType::OpenCode) {
            let omo_pair = match provider.category.as_deref() {
                Some("omo") => Some((&crate::services::omo::STANDARD, &crate::services::omo::SLIM)),
                Some("omo-slim") => {
                    Some((&crate::services::omo::SLIM, &crate::services::omo::STANDARD))
                }
                _ => None,
            };
            if let Some((enable, disable)) = omo_pair {
                state
                    .db
                    .set_omo_provider_current(app_type.as_str(), id, enable.category)?;
                crate::services::OmoService::write_config_to_file(state, enable)?;
                let _ = crate::services::OmoService::delete_config_file(disable);
                return Ok(SwitchResult::default());
            }
        }

        let mut result = SwitchResult::default();

        // Backfill: Backfill current live config to current provider
        // Use effective current provider (validated existence) to ensure backfill targets valid provider
        let current_id = crate::settings::get_effective_current_provider(&state.db, &app_type)?;

        if let Some(current_id) = current_id {
            if current_id != id {
                // Additive mode apps - all providers coexist in the same file,
                // no backfill needed (backfill is for exclusive mode apps like Claude/Codex/Gemini)
                if !app_type.is_additive_mode() {
                    // Only backfill when switching to a different provider
                    if let Ok(live_config) = read_live_settings(app_type.clone()) {
                        if let Some(mut current_provider) = providers.get(&current_id).cloned() {
                            current_provider.settings_config =
                                strip_common_config_from_live_settings(
                                    state.db.as_ref(),
                                    &app_type,
                                    &current_provider,
                                    live_config,
                                );
                            if let Err(e) =
                                state.db.save_provider(app_type.as_str(), &current_provider)
                            {
                                log::warn!("Backfill failed: {e}");
                                result
                                    .warnings
                                    .push(format!("backfill_failed:{current_id}"));
                            }
                        }
                    }
                }
            }
        }

        // Codex publishes its credential/config pair before exposing the new current provider.
        let codex_live_written = if matches!(app_type, AppType::Codex) {
            write_live_with_common_config(state.db.as_ref(), &app_type, provider)?;
            true
        } else {
            false
        };

        // Additive mode apps skip setting is_current (no such concept)
        if !app_type.is_additive_mode() {
            // Update local settings (device-level, takes priority)
            crate::settings::set_current_provider(&app_type, Some(id))?;

            // Update database is_current (as default for new devices)
            state.db.set_current_provider(app_type.as_str(), id)?;
        }

        // Sync to live (write_gemini_live handles security flag internally for Gemini)
        if !codex_live_written {
            write_live_with_common_config(state.db.as_ref(), &app_type, provider)?;
        }

        // Hermes is additive, so "switching" doesn't overwrite a live config file
        // — we instead update the top-level `model:` section to point at this
        // provider's first declared model. Without this, clicking "switch" would
        // only shuffle entries in custom_providers[] while Hermes keeps using
        // whatever `model.provider` was set before.
        if matches!(app_type, AppType::Hermes) {
            if let Err(e) =
                crate::hermes_config::apply_switch_defaults(&provider.id, &provider.settings_config)
            {
                log::warn!(
                    "Failed to update Hermes model defaults after switching to '{}': {e}",
                    provider.id
                );
                result
                    .warnings
                    .push(format!("hermes_model_defaults_failed:{}", provider.id));
            }
        }

        // For additive-mode providers that were DB-only (live_config_managed == Some(false)),
        // flip the flag to true now that the provider has been successfully written to the live
        // file. This ensures sync_all_providers_to_live() will include it on future syncs.
        //
        // If persisting the marker fails, roll back the just-written live config so we don't leave
        // the provider in a silent inconsistent state (present in live, but still marked DB-only).
        if app_type.is_additive_mode() && Self::provider_live_config_managed(provider) != Some(true)
        {
            let mut updated = provider.clone();
            Self::set_provider_live_config_managed(&mut updated, true);
            if let Err(e) = state.db.save_provider(app_type.as_str(), &updated) {
                let rollback_result = match app_type {
                    AppType::OpenCode => remove_opencode_provider_from_live(&provider.id),
                    AppType::OpenClaw => remove_openclaw_provider_from_live(&provider.id),
                    AppType::Hermes => remove_hermes_provider_from_live(&provider.id),
                    _ => Ok(()),
                };

                match rollback_result {
                    Ok(()) => {
                        return Err(AppError::Message(format!(
                            "Failed to persist live_config_managed for '{}' after writing live config; live changes were rolled back: {e}",
                            provider.id
                        )));
                    }
                    Err(rollback_err) => {
                        return Err(AppError::Message(format!(
                            "Failed to persist live_config_managed for '{}' after writing live config: {e}; additionally failed to roll back live config: {rollback_err}",
                            provider.id
                        )));
                    }
                }
            }
        }

        // Sync MCP
        McpService::sync_all_enabled(state)?;

        Ok(result)
    }

    /// Sync current provider to live configuration (re-export)
    pub fn sync_current_to_live(state: &AppState) -> Result<(), AppError> {
        sync_current_to_live(state)
    }

    pub fn sync_current_provider_for_app(
        state: &AppState,
        app_type: AppType,
    ) -> Result<(), AppError> {
        if app_type.is_additive_mode() {
            return sync_current_provider_for_app_to_live(state, &app_type);
        }

        let current_id =
            match crate::settings::get_effective_current_provider(&state.db, &app_type)? {
                Some(id) => id,
                None => return Ok(()),
            };

        let providers = state.db.get_all_providers(app_type.as_str())?;
        let Some(provider) = providers.get(&current_id) else {
            return Ok(());
        };

        let takeover_enabled =
            futures::executor::block_on(state.db.get_proxy_config_for_app(app_type.as_str()))
                .map(|config| config.enabled)
                .unwrap_or(false);

        let has_live_backup =
            futures::executor::block_on(state.db.get_live_backup(app_type.as_str()))
                .ok()
                .flatten()
                .is_some();

        let live_taken_over = state
            .proxy_service
            .detect_takeover_in_live_config_for_app(&app_type);

        if takeover_enabled && !live_taken_over {
            futures::executor::block_on(
                state
                    .proxy_service
                    .clear_takeover_state_for_app(app_type.as_str()),
            )
            .map_err(AppError::Message)?;
            return Err(AppError::Message(format!(
                "{} proxy takeover ownership was lost; disable the foreign proxy before syncing",
                app_type.as_str()
            )));
        }

        if takeover_enabled && (has_live_backup || live_taken_over) {
            futures::executor::block_on(
                state
                    .proxy_service
                    .update_live_backup_from_provider(app_type.as_str(), provider),
            )
            .map_err(|e| AppError::Message(format!("更新 Live 备份失败: {e}")))?;
            return Ok(());
        }

        sync_current_provider_for_app_to_live(state, &app_type)
    }

    /// 把一个通用配置文本解析为规范化结构：`Codex` 用 TOML，`Claude`/`Gemini` 用 JSON。
    /// 解析失败时返回空对象，所有比较调用方将其视为「无通用部分」。
    fn parse_common_text_as_value(
        app_type: &AppType,
        text: &str,
    ) -> Result<serde_json::Value, AppError> {
        if text.trim().is_empty() {
            return Ok(serde_json::Value::Object(serde_json::Map::new()));
        }
        match app_type {
            AppType::Codex => {
                serde_json::to_value(toml::from_str::<toml::Value>(text).map_err(|e| {
                    AppError::InvalidInput(format!("Invalid Codex legacy common config: {e}"))
                })?)
                .map_err(|e| AppError::Message(format!("Invalid Codex common config value: {e}")))
            }
            _ => serde_json::from_str(text).map_err(|e| {
                AppError::InvalidInput(format!(
                    "Invalid {} common config JSON: {e}",
                    app_type.as_str()
                ))
            }),
        }
    }

    /// 提取 settings 中与 default（非空）共有的、**值有差异**的字段，这些是 AC5 所述
    /// 「legacy common portion」超出 default 的部分。路由字段与被禁用的 forbidden 字段
    /// 永远不会进入这个集合。返回值格式为原生 JSON/TOML 文本（空则空串）。
    ///
    /// 对比方式：结构与值与 `default_value`都反转来。对四个形参，主要最后步骤均可以匹配。
    fn extract_differing_legacy_common(
        app_type: &AppType,
        settings: &Value,
        default_value: &Value,
        forbidden_paths: &std::collections::HashSet<String>,
    ) -> String {
        let filtered = Self::filter_value_to_differing_common(app_type, settings, default_value);
        if filtered.as_object().is_some_and(serde_json::Map::is_empty) {
            return String::new();
        }
        let body =
            crate::layered_config::render_config_text(app_type, &filtered).unwrap_or_default();
        if body.trim().is_empty() {
            return String::new();
        }
        // Profiles 保存 flat env 层级，将嵌套的 `env` 平化；只有真的有字段时才保留
        let profile_value = Self::flatten_common_for_profile(app_type, filtered);
        // 移除 forbidden 字段
        let profile_value =
            Self::strip_forbidden_from_profile(app_type, profile_value, forbidden_paths);
        let text =
            crate::layered_config::render_config_text(app_type, &profile_value).unwrap_or_default();
        text.trim().to_string()
    }

    /// 过滤 settings：保留字段 key 存在于 default（同路径）、且键路径值不同・非路由・非 forbidden。
    /// 组成为新 layered common 结构性部分的 JSON Value（嵌套结构）。
    fn filter_value_to_differing_common(
        app_type: &AppType,
        settings: &Value,
        default_value: &Value,
    ) -> serde_json::Value {
        let mut result = serde_json::Map::new();
        if let (Some(settings_map), Some(default_map)) =
            (settings.as_object(), default_value.as_object())
        {
            for (key, settings_value) in settings_map {
                if crate::layered_config::is_routing_path(app_type, key)
                    || crate::layered_config::has_nested_routing_under(app_type, key)
                {
                    continue;
                }
                let Some(default_value) = default_map.get(key) else {
                    continue;
                };
                if settings_value != default_value {
                    result.insert(key.clone(), settings_value.clone());
                }
            }
        }
        serde_json::Value::Object(result)
    }

    /// Gemini 的 profile 内容约定是「env 内部字段平铺」。把嵌套的 `{"env":{...}}` 转回 flat。
    /// 其他应用原样保留。
    fn flatten_common_for_profile(
        app_type: &AppType,
        value: serde_json::Value,
    ) -> serde_json::Value {
        if !matches!(app_type, AppType::Gemini) {
            return value;
        }
        if let Value::Object(mut map) = value {
            if let Some(Value::Object(env_map)) = map.remove("env") {
                for (key, value) in env_map {
                    map.insert(key, value);
                }
            }
            return Value::Object(map);
        }
        value
    }

    /// 从 profile 内容中移除 forbidden 字段（路径级）。仅处理顶层与一层嵌套。
    fn strip_forbidden_from_profile(
        app_type: &AppType,
        mut value: serde_json::Value,
        forbidden_paths: &std::collections::HashSet<String>,
    ) -> serde_json::Value {
        if let Some(map) = value.as_object_mut() {
            for path in forbidden_paths {
                let mut parts = path.split('.');
                let Some(first) = parts.next() else { continue };
                match parts.next() {
                    None => {
                        map.remove(first);
                    }
                    Some(second) => {
                        if parts.next().is_none() {
                            if let Some(Value::Object(nested)) = map.get_mut(first) {
                                nested.remove(second);
                            }
                        }
                    }
                }
            }
        }
        // codex：仅当其生效路由前沿即可，如果需要使用先 extrinsic forbidden 的编码
        if matches!(app_type, AppType::Codex) {
            if let Ok(parsable) = toml::from_str::<toml::Value>(
                &crate::layered_config::render_config_text(app_type, &value).unwrap_or_default(),
            ) {
                // Ok(parsable) 保持启用。没有更深入的分级解析。
                return serde_json::to_value(parsable).unwrap_or(value);
            }
        }
        value
    }

    pub fn migrate_legacy_common_config_usage(
        state: &AppState,
        app_type: AppType,
        legacy_snippet: &str,
    ) -> Result<(), AppError> {
        if !Self::supports_common_config_profiles(&app_type) || legacy_snippet.trim().is_empty() {
            return Ok(());
        }

        let (safe_snippet, forbidden_paths) =
            sanitize_legacy_common_config_content(&app_type, legacy_snippet)?;
        let default_id = format!("{}-default", app_type.as_str());

        // AC1: default 的内容取自 live Harness 的非路由部分；只有 live 为空时才回退到
        // DB 备份的 legacy snippet。运行时 `list_profiles_with_live_default` 会用 live
        // 再次覆盖显示，这里写入 DB default 行只是为了产生一个种子。
        let live_common =
            crate::layered_config::read_live_common_config(&app_type).unwrap_or_default();
        let live_has_fields = live_common
            .as_object()
            .is_some_and(|object| !object.is_empty());
        let default_content = if live_has_fields {
            crate::layered_config::render_config_text(&app_type, &live_common)
                .unwrap_or_else(|_| safe_snippet.clone())
        } else {
            safe_snippet.clone()
        };

        let default_common_value = if live_has_fields {
            live_common.clone()
        } else {
            Self::parse_common_text_as_value(&app_type, &default_content)
                .unwrap_or_else(|_| serde_json::Value::Object(serde_json::Map::new()))
        };

        let providers = state.db.get_all_providers(app_type.as_str())?;
        let forbidden_paths_set: std::collections::HashSet<String> =
            forbidden_paths.iter().cloned().collect();
        // AC6: 相同 common 文本复用同一个迁移档案，避免重复创建。预生成 uuid 以便在单一事务内创建。
        let mut migration_profiles: HashMap<String, String> = HashMap::new();
        let mut owned_forbidden_paths = std::collections::HashSet::new();

        // 预计算所有变更，不写 DB；所有写入将在下面的单一 savepoint 中完成（AC9）。
        // 每个 provider 变更记两项：(原 provider id, profile_id_or_default, content_or_empty, stripped_settings)
        struct ProviderMutation {
            provider: crate::provider::Provider,
        }
        struct ProfileToCreate {
            id: String,
            content: String,
        }
        let mut provider_mutations: Vec<ProviderMutation> = Vec::new();
        let mut profiles_to_create: Vec<ProfileToCreate> = Vec::new();

        for provider in providers.values() {
            if Self::common_config_profile_id(provider).is_some() {
                continue;
            }
            let explicit_enabled = provider
                .meta
                .as_ref()
                .and_then(|meta| meta.common_config_enabled);
            let structurally_enabled = explicit_enabled.is_none()
                && common_config_content_has_fields(&app_type, &safe_snippet)
                && live::provider_uses_common_config(&app_type, provider, Some(&safe_snippet));
            let enabled = explicit_enabled.unwrap_or(structurally_enabled);
            if !enabled {
                let mut detached_provider = provider.clone();
                let meta = detached_provider.meta.get_or_insert_with(Default::default);
                meta.common_config_enabled = Some(false);
                meta.common_config_profile_id = None;
                provider_mutations.push(ProviderMutation {
                    provider: detached_provider,
                });
                continue;
            }

            let mut updated_provider = provider.clone();

            // AC3: 在路由边界内把 provider 的 legacy common 部分（即入参 safe_snippet 所声明、
            // 且与值有关的字段）从 routing 中剥离开来。
            let common_in_scope = Self::extract_differing_legacy_common(
                &app_type,
                &updated_provider.settings_config,
                &default_common_value,
                &forbidden_paths_set,
            );
            let common_is_empty = common_in_scope.trim().is_empty();

            // AC5/AC6: 存在超出 default 的差异字段 → 复用或预制迁移档案 uuid。
            let profile_id = if common_is_empty {
                default_id.clone()
            } else {
                match migration_profiles.get(common_in_scope.trim()) {
                    Some(existing_id) => existing_id.clone(),
                    None => {
                        let new_id = uuid::Uuid::new_v4().to_string();
                        migration_profiles
                            .insert(common_in_scope.trim().to_string(), new_id.clone());
                        profiles_to_create.push(ProfileToCreate {
                            id: new_id.clone(),
                            content: common_in_scope.clone(),
                        });
                        new_id
                    }
                }
            };

            let reference_content = if common_is_empty {
                default_content.clone()
            } else {
                common_in_scope.clone()
            };
            let mut stripped_settings = live::remove_common_config_from_settings(
                &app_type,
                &updated_provider.settings_config,
                &reference_content,
            )?;

            if !forbidden_paths.is_empty() {
                stripped_settings = materialize_legacy_forbidden_fields(
                    &app_type,
                    &stripped_settings,
                    legacy_snippet,
                )?;
                owned_forbidden_paths.extend(forbidden_paths.iter().cloned());
            }

            let meta = updated_provider.meta.get_or_insert_with(Default::default);
            meta.common_config_enabled = Some(true);
            meta.common_config_profile_id = Some(profile_id);
            updated_provider.settings_config = stripped_settings;
            provider_mutations.push(ProviderMutation {
                provider: updated_provider,
            });
        }

        let orphan_paths: Vec<String> = forbidden_paths
            .into_iter()
            .filter(|path| !owned_forbidden_paths.contains(path))
            .collect();
        let report = serde_json::json!({"paths": orphan_paths});

        // AC9: 所有 Lite DB 写入都在单一 savepoint 里。任一步出错 → 全量回滚并返回错误。
        let mut conn = crate::database::lock_conn!(state.db.conn);
        let tx = conn
            .transaction()
            .map_err(|e| AppError::Database(e.to_string()))?;
        {
            crate::database::Database::replace_common_config_profile_content_for_migration_on_conn(
                &tx,
                app_type.as_str(),
                &default_id,
                &default_content,
            )?;
            for profile in &profiles_to_create {
                crate::database::Database::create_common_config_profile_with_id_on_tx(
                    &tx,
                    app_type.as_str(),
                    profile.content.trim(),
                    Some(&profile.id),
                )?;
            }
            for mutation in &provider_mutations {
                #[cfg(feature = "test-hooks")]
                inject_common_config_transaction_fault(
                    CommonConfigTransactionFault::MigrationSaveProvider,
                )?;
                crate::database::Database::save_provider_on_tx(
                    &tx,
                    app_type.as_str(),
                    &mutation.provider,
                )?;
            }
            crate::database::Database::set_setting_on_conn(
                &tx,
                &format!("common_config_migration_report_{}", app_type.as_str()),
                &report.to_string(),
            )?;
            crate::database::Database::delete_setting_on_conn(
                &tx,
                &format!("common_config_{}", app_type.as_str()),
            )?;
        }
        tx.commit().map_err(|e| AppError::Database(e.to_string()))?;

        Ok(())
    }

    pub fn migrate_legacy_common_config_usage_if_needed(
        state: &AppState,
        app_type: AppType,
    ) -> Result<(), AppError> {
        if app_type.is_additive_mode() {
            return Ok(());
        }

        let Some(snippet) = state.db.get_config_snippet(app_type.as_str())? else {
            return Ok(());
        };

        if snippet.trim().is_empty() {
            return Ok(());
        }

        Self::migrate_legacy_common_config_usage(state, app_type, &snippet)
    }

    /// Extract common config snippet from current provider
    ///
    /// Extracts the current provider's configuration and removes provider-specific fields
    /// (API keys, model settings, endpoints) to create a reusable common config snippet.
    pub fn extract_common_config_snippet(
        state: &AppState,
        app_type: AppType,
    ) -> Result<String, AppError> {
        // Get current provider
        let current_id = Self::current(state, app_type.clone())?;
        if current_id.is_empty() {
            return Err(AppError::Message("No current provider".to_string()));
        }

        let providers = state.db.get_all_providers(app_type.as_str())?;
        let provider = providers
            .get(&current_id)
            .ok_or_else(|| AppError::Message(format!("Provider {current_id} not found")))?;

        match app_type {
            AppType::Claude => Self::extract_claude_common_config(&provider.settings_config),
            AppType::ClaudeDesktop => Ok(String::new()),
            AppType::Codex => Self::extract_codex_common_config(&provider.settings_config),
            AppType::Gemini => Self::extract_gemini_common_config(&provider.settings_config),
            AppType::OpenCode => Self::extract_opencode_common_config(&provider.settings_config),
            AppType::OpenClaw => Self::extract_openclaw_common_config(&provider.settings_config),
            AppType::Hermes => Ok(String::new()), // Hermes doesn't use common config snippets
        }
    }

    /// Extract common config snippet from a config value (e.g. editor content).
    pub fn extract_common_config_snippet_from_settings(
        app_type: AppType,
        settings_config: &Value,
    ) -> Result<String, AppError> {
        match app_type {
            AppType::Claude => Self::extract_claude_common_config(settings_config),
            AppType::ClaudeDesktop => Ok(String::new()),
            AppType::Codex => Self::extract_codex_common_config(settings_config),
            AppType::Gemini => Self::extract_gemini_common_config(settings_config),
            AppType::OpenCode => Self::extract_opencode_common_config(settings_config),
            AppType::OpenClaw => Self::extract_openclaw_common_config(settings_config),
            AppType::Hermes => Ok(String::new()), // Hermes doesn't use common config snippets
        }
    }

    /// Extract common config for Claude (JSON format)
    fn extract_claude_common_config(settings: &Value) -> Result<String, AppError> {
        let mut config = settings.clone();

        // Fields to exclude from common config
        const ENV_EXCLUDES: &[&str] = &[
            // Auth
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_AUTH_TOKEN",
            // Models and Claude Code model-menu display names
            "ANTHROPIC_MODEL",
            "ANTHROPIC_REASONING_MODEL", // legacy: 已废弃，但旧配置可能残留
            "ANTHROPIC_DEFAULT_HAIKU_MODEL",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL_NAME",
            "ANTHROPIC_DEFAULT_FABLE_MODEL",
            "ANTHROPIC_DEFAULT_FABLE_MODEL_NAME",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL_NAME",
            "ANTHROPIC_DEFAULT_SONNET_MODEL",
            "ANTHROPIC_DEFAULT_SONNET_MODEL_NAME",
            // Endpoint
            "ANTHROPIC_BASE_URL",
        ];

        const TOP_LEVEL_EXCLUDES: &[&str] = &[
            "apiBaseUrl",
            // Legacy model fields
            "primaryModel",
            "smallFastModel",
        ];

        // Remove env fields
        if let Some(env) = config.get_mut("env").and_then(|v| v.as_object_mut()) {
            for key in ENV_EXCLUDES {
                env.remove(*key);
            }
            // If env is empty after removal, remove the env object itself
            if env.is_empty() {
                config.as_object_mut().map(|obj| obj.remove("env"));
            }
        }

        // Remove top-level fields
        if let Some(obj) = config.as_object_mut() {
            for key in TOP_LEVEL_EXCLUDES {
                obj.remove(*key);
            }
        }

        config = sanitize_extracted_json_common_config(&AppType::Claude, &config);

        // Check if result is empty
        if config.as_object().is_none_or(|obj| obj.is_empty()) {
            return Ok("{}".to_string());
        }

        serde_json::to_string_pretty(&config)
            .map_err(|e| AppError::Message(format!("Serialization failed: {e}")))
    }

    /// Extract common config for Codex (TOML format)
    fn extract_codex_common_config(settings: &Value) -> Result<String, AppError> {
        // Codex config is stored as { "auth": {...}, "config": "toml string" }
        let config_toml = settings
            .get("config")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if config_toml.is_empty() {
            return Ok(String::new());
        }

        sanitize_extracted_codex_common_config(config_toml)
    }

    /// Extract common config for Gemini (JSON format)
    ///
    /// Extracts `.env` values while excluding provider-specific credentials:
    /// - GOOGLE_GEMINI_BASE_URL
    /// - GEMINI_API_KEY
    fn extract_gemini_common_config(settings: &Value) -> Result<String, AppError> {
        let env = settings.get("env").and_then(|v| v.as_object());

        let mut snippet = serde_json::Map::new();
        if let Some(env) = env {
            for (key, value) in env {
                let Value::String(v) = value else {
                    continue;
                };
                let trimmed = v.trim();
                if !trimmed.is_empty() {
                    snippet.insert(key.to_string(), Value::String(trimmed.to_string()));
                }
            }
        }

        let sanitized =
            sanitize_extracted_json_common_config(&AppType::Gemini, &Value::Object(snippet));
        if sanitized.as_object().is_none_or(|object| object.is_empty()) {
            return Ok("{}".to_string());
        }

        serde_json::to_string_pretty(&sanitized)
            .map_err(|e| AppError::Message(format!("Serialization failed: {e}")))
    }

    /// Extract common config for OpenCode (JSON format)
    fn extract_opencode_common_config(settings: &Value) -> Result<String, AppError> {
        // OpenCode uses a different config structure with npm, options, models
        // For common config, we exclude provider-specific fields like apiKey
        let mut config = settings.clone();

        // Remove provider-specific fields
        if let Some(obj) = config.as_object_mut() {
            if let Some(options) = obj.get_mut("options").and_then(|v| v.as_object_mut()) {
                options.remove("apiKey");
                options.remove("baseURL");
            }
            // Keep npm and models as they might be common
        }

        if config.is_null() || (config.is_object() && config.as_object().unwrap().is_empty()) {
            return Ok("{}".to_string());
        }

        serde_json::to_string_pretty(&config)
            .map_err(|e| AppError::Message(format!("Serialization failed: {e}")))
    }

    /// Extract common config for OpenClaw (JSON format)
    fn extract_openclaw_common_config(settings: &Value) -> Result<String, AppError> {
        // OpenClaw uses a different config structure with baseUrl, apiKey, api, models
        // For common config, we exclude provider-specific fields like apiKey
        let mut config = settings.clone();

        // Remove provider-specific fields
        if let Some(obj) = config.as_object_mut() {
            obj.remove("apiKey");
            obj.remove("baseUrl");
            // Keep api and models as they might be common
        }

        if config.is_null() || (config.is_object() && config.as_object().unwrap().is_empty()) {
            return Ok("{}".to_string());
        }

        serde_json::to_string_pretty(&config)
            .map_err(|e| AppError::Message(format!("Serialization failed: {e}")))
    }

    /// Import default configuration from live files (re-export)
    ///
    /// Returns `Ok(true)` if imported, `Ok(false)` if skipped.
    pub fn import_default_config(state: &AppState, app_type: AppType) -> Result<bool, AppError> {
        import_default_config(state, app_type)
    }

    pub fn should_import_default_config_on_startup(
        state: &AppState,
        app_type: &AppType,
    ) -> Result<bool, AppError> {
        should_import_default_config_on_startup(state, app_type)
    }

    /// Read current live settings (re-export)
    pub fn read_live_settings(app_type: AppType) -> Result<Value, AppError> {
        read_live_settings(app_type)
    }

    /// Get custom endpoints list (re-export)
    pub fn get_custom_endpoints(
        state: &AppState,
        app_type: AppType,
        provider_id: &str,
    ) -> Result<Vec<CustomEndpoint>, AppError> {
        endpoints::get_custom_endpoints(state, app_type, provider_id)
    }

    /// Add custom endpoint (re-export)
    pub fn add_custom_endpoint(
        state: &AppState,
        app_type: AppType,
        provider_id: &str,
        url: String,
    ) -> Result<(), AppError> {
        endpoints::add_custom_endpoint(state, app_type, provider_id, url)
    }

    /// Remove custom endpoint (re-export)
    pub fn remove_custom_endpoint(
        state: &AppState,
        app_type: AppType,
        provider_id: &str,
        url: String,
    ) -> Result<(), AppError> {
        endpoints::remove_custom_endpoint(state, app_type, provider_id, url)
    }

    /// Update endpoint last used timestamp (re-export)
    pub fn update_endpoint_last_used(
        state: &AppState,
        app_type: AppType,
        provider_id: &str,
        url: String,
    ) -> Result<(), AppError> {
        endpoints::update_endpoint_last_used(state, app_type, provider_id, url)
    }

    /// Update provider sort order
    pub fn update_sort_order(
        state: &AppState,
        app_type: AppType,
        updates: Vec<ProviderSortUpdate>,
    ) -> Result<bool, AppError> {
        let mut providers = state.db.get_all_providers(app_type.as_str())?;

        for update in updates {
            if let Some(provider) = providers.get_mut(&update.id) {
                provider.sort_index = Some(update.sort_index);
                state.db.save_provider(app_type.as_str(), provider)?;
            }
        }

        Ok(true)
    }

    pub(crate) fn write_gemini_live(provider: &Provider) -> Result<(), AppError> {
        write_gemini_live(provider)
    }

    fn validate_provider_settings(app_type: &AppType, provider: &Provider) -> Result<(), AppError> {
        match app_type {
            AppType::Claude => {
                if !provider.settings_config.is_object() {
                    return Err(AppError::localized(
                        "provider.claude.settings.not_object",
                        "Claude 配置必须是 JSON 对象",
                        "Claude configuration must be a JSON object",
                    ));
                }
            }
            AppType::ClaudeDesktop => {
                crate::claude_desktop_config::validate_provider(provider)?;
            }
            AppType::Codex => {
                let settings = provider.settings_config.as_object().ok_or_else(|| {
                    AppError::localized(
                        "provider.codex.settings.not_object",
                        "Codex 配置必须是 JSON 对象",
                        "Codex configuration must be a JSON object",
                    )
                })?;

                let auth = settings.get("auth").ok_or_else(|| {
                    AppError::localized(
                        "provider.codex.auth.missing",
                        format!("供应商 {} 缺少 auth 配置", provider.id),
                        format!("Provider {} is missing auth configuration", provider.id),
                    )
                })?;
                if !auth.is_object() {
                    return Err(AppError::localized(
                        "provider.codex.auth.not_object",
                        format!("供应商 {} 的 auth 配置必须是 JSON 对象", provider.id),
                        format!(
                            "Provider {} auth configuration must be a JSON object",
                            provider.id
                        ),
                    ));
                }

                if let Some(config_value) = settings.get("config") {
                    if !(config_value.is_string() || config_value.is_null()) {
                        return Err(AppError::localized(
                            "provider.codex.config.invalid_type",
                            "Codex config 字段必须是字符串",
                            "Codex config field must be a string",
                        ));
                    }
                    if let Some(cfg_text) = config_value.as_str() {
                        crate::codex_config::validate_config_toml(cfg_text)?;
                    }
                }
            }
            AppType::Gemini => {
                use crate::gemini_config::validate_gemini_settings;
                validate_gemini_settings(&provider.settings_config)?
            }
            AppType::OpenCode => {
                // OpenCode uses a different config structure: { npm, options, models }
                // Basic validation - must be an object
                if !provider.settings_config.is_object() {
                    return Err(AppError::localized(
                        "provider.opencode.settings.not_object",
                        "OpenCode 配置必须是 JSON 对象",
                        "OpenCode configuration must be a JSON object",
                    ));
                }
            }
            AppType::OpenClaw => {
                // OpenClaw uses config structure: { baseUrl, apiKey, api, models }
                // Basic validation - must be an object
                if !provider.settings_config.is_object() {
                    return Err(AppError::localized(
                        "provider.openclaw.settings.not_object",
                        "OpenClaw 配置必须是 JSON 对象",
                        "OpenClaw configuration must be a JSON object",
                    ));
                }
            }
            AppType::Hermes => {
                // Hermes: accept any JSON object for now
                if !provider.settings_config.is_object() {
                    return Err(AppError::localized(
                        "provider.hermes.settings.not_object",
                        "Hermes 配置必须是 JSON 对象",
                        "Hermes configuration must be a JSON object",
                    ));
                }
            }
        }

        Ok(())
    }

    #[allow(dead_code)]
    fn extract_credentials(
        provider: &Provider,
        app_type: &AppType,
    ) -> Result<(String, String), AppError> {
        match app_type {
            AppType::Claude => {
                let env = provider
                    .settings_config
                    .get("env")
                    .and_then(|v| v.as_object())
                    .ok_or_else(|| {
                        AppError::localized(
                            "provider.claude.env.missing",
                            "配置格式错误: 缺少 env",
                            "Invalid configuration: missing env section",
                        )
                    })?;

                let api_key = env
                    .get("ANTHROPIC_AUTH_TOKEN")
                    .or_else(|| env.get("ANTHROPIC_API_KEY"))
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        AppError::localized(
                            "provider.claude.api_key.missing",
                            "缺少 API Key",
                            "API key is missing",
                        )
                    })?
                    .to_string();

                let base_url = env
                    .get("ANTHROPIC_BASE_URL")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        AppError::localized(
                            "provider.claude.base_url.missing",
                            "缺少 ANTHROPIC_BASE_URL 配置",
                            "Missing ANTHROPIC_BASE_URL configuration",
                        )
                    })?
                    .to_string();

                Ok((api_key, base_url))
            }
            AppType::ClaudeDesktop => {
                let credentials =
                    crate::claude_desktop_config::direct_gateway_credentials(provider)?;
                Ok((credentials.api_key, credentials.base_url))
            }
            AppType::Codex => {
                let auth = provider
                    .settings_config
                    .get("auth")
                    .and_then(|v| v.as_object())
                    .ok_or_else(|| {
                        AppError::localized(
                            "provider.codex.auth.missing",
                            "配置格式错误: 缺少 auth",
                            "Invalid configuration: missing auth section",
                        )
                    })?;

                let api_key = auth
                    .get("OPENAI_API_KEY")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        AppError::localized(
                            "provider.codex.api_key.missing",
                            "缺少 API Key",
                            "API key is missing",
                        )
                    })?
                    .to_string();

                let config_toml = provider
                    .settings_config
                    .get("config")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");

                let base_url = if config_toml.contains("base_url") {
                    let re = Regex::new(r#"base_url\s*=\s*["']([^"']+)["']"#).map_err(|e| {
                        AppError::localized(
                            "provider.regex_init_failed",
                            format!("正则初始化失败: {e}"),
                            format!("Failed to initialize regex: {e}"),
                        )
                    })?;
                    re.captures(config_toml)
                        .and_then(|caps| caps.get(1))
                        .map(|m| m.as_str().to_string())
                        .ok_or_else(|| {
                            AppError::localized(
                                "provider.codex.base_url.invalid",
                                "config.toml 中 base_url 格式错误",
                                "base_url in config.toml has invalid format",
                            )
                        })?
                } else {
                    return Err(AppError::localized(
                        "provider.codex.base_url.missing",
                        "config.toml 中缺少 base_url 配置",
                        "base_url is missing from config.toml",
                    ));
                };

                Ok((api_key, base_url))
            }
            AppType::Gemini => {
                use crate::gemini_config::json_to_env;

                let env_map = json_to_env(&provider.settings_config)?;

                let api_key = env_map.get("GEMINI_API_KEY").cloned().ok_or_else(|| {
                    AppError::localized(
                        "gemini.missing_api_key",
                        "缺少 GEMINI_API_KEY",
                        "Missing GEMINI_API_KEY",
                    )
                })?;

                let base_url = env_map
                    .get("GOOGLE_GEMINI_BASE_URL")
                    .cloned()
                    .unwrap_or_else(|| "https://generativelanguage.googleapis.com".to_string());

                Ok((api_key, base_url))
            }
            AppType::OpenCode => {
                // OpenCode uses options.apiKey and options.baseURL
                let options = provider
                    .settings_config
                    .get("options")
                    .and_then(|v| v.as_object())
                    .ok_or_else(|| {
                        AppError::localized(
                            "provider.opencode.options.missing",
                            "配置格式错误: 缺少 options",
                            "Invalid configuration: missing options section",
                        )
                    })?;

                let api_key = options
                    .get("apiKey")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        AppError::localized(
                            "provider.opencode.api_key.missing",
                            "缺少 API Key",
                            "API key is missing",
                        )
                    })?
                    .to_string();

                let base_url = options
                    .get("baseURL")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                Ok((api_key, base_url))
            }
            AppType::OpenClaw | AppType::Hermes => {
                // OpenClaw/Hermes use apiKey and baseUrl directly on the object
                let api_key = provider
                    .settings_config
                    .get("apiKey")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        AppError::localized(
                            "provider.openclaw.api_key.missing",
                            "缺少 API Key",
                            "API key is missing",
                        )
                    })?
                    .to_string();

                let base_url = provider
                    .settings_config
                    .get("baseUrl")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                Ok((api_key, base_url))
            }
        }
    }
}

/// Normalize Claude model keys in a JSON value
///
/// Reads old key (ANTHROPIC_SMALL_FAST_MODEL), writes new keys (DEFAULT_*), and deletes old key.
pub(crate) fn normalize_claude_models_in_value(settings: &mut Value) -> bool {
    let mut changed = false;
    let env = match settings.get_mut("env").and_then(|v| v.as_object_mut()) {
        Some(obj) => obj,
        None => return changed,
    };

    let model = env
        .get("ANTHROPIC_MODEL")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let small_fast = env
        .get("ANTHROPIC_SMALL_FAST_MODEL")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let current_haiku = env
        .get("ANTHROPIC_DEFAULT_HAIKU_MODEL")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let current_sonnet = env
        .get("ANTHROPIC_DEFAULT_SONNET_MODEL")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let current_opus = env
        .get("ANTHROPIC_DEFAULT_OPUS_MODEL")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let target_haiku = current_haiku
        .or_else(|| small_fast.clone())
        .or_else(|| model.clone());
    let target_sonnet = current_sonnet
        .or_else(|| model.clone())
        .or_else(|| small_fast.clone());
    let target_opus = current_opus
        .or_else(|| model.clone())
        .or_else(|| small_fast.clone());

    if env.get("ANTHROPIC_DEFAULT_HAIKU_MODEL").is_none() {
        if let Some(v) = target_haiku {
            env.insert(
                "ANTHROPIC_DEFAULT_HAIKU_MODEL".to_string(),
                Value::String(v),
            );
            changed = true;
        }
    }
    if env.get("ANTHROPIC_DEFAULT_SONNET_MODEL").is_none() {
        if let Some(v) = target_sonnet {
            env.insert(
                "ANTHROPIC_DEFAULT_SONNET_MODEL".to_string(),
                Value::String(v),
            );
            changed = true;
        }
    }
    if env.get("ANTHROPIC_DEFAULT_OPUS_MODEL").is_none() {
        if let Some(v) = target_opus {
            env.insert("ANTHROPIC_DEFAULT_OPUS_MODEL".to_string(), Value::String(v));
            changed = true;
        }
    }

    if env.remove("ANTHROPIC_SMALL_FAST_MODEL").is_some() {
        changed = true;
    }

    changed
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProviderSortUpdate {
    pub id: String,
    #[serde(rename = "sortIndex")]
    pub sort_index: usize,
}

// ============================================================================
// 统一供应商（Universal Provider）服务方法
// ============================================================================

use crate::provider::UniversalProvider;
use std::collections::HashMap;

impl ProviderService {
    /// 获取所有统一供应商
    pub fn list_universal(
        state: &AppState,
    ) -> Result<HashMap<String, UniversalProvider>, AppError> {
        state.db.get_all_universal_providers()
    }

    /// 获取单个统一供应商
    pub fn get_universal(
        state: &AppState,
        id: &str,
    ) -> Result<Option<UniversalProvider>, AppError> {
        state.db.get_universal_provider(id)
    }

    /// 添加或更新统一供应商（不自动同步，需手动调用 sync_universal_to_apps）
    pub fn upsert_universal(
        state: &AppState,
        provider: UniversalProvider,
    ) -> Result<bool, AppError> {
        // 保存统一供应商
        state.db.save_universal_provider(&provider)?;

        Ok(true)
    }

    /// 删除统一供应商
    pub fn delete_universal(state: &AppState, id: &str) -> Result<bool, AppError> {
        // 获取统一供应商（用于删除生成的子供应商）
        let provider = state.db.get_universal_provider(id)?;

        // 删除统一供应商
        state.db.delete_universal_provider(id)?;

        // 删除生成的子供应商
        if let Some(p) = provider {
            if p.apps.claude {
                let claude_id = format!("universal-claude-{id}");
                let _ = state.db.delete_provider("claude", &claude_id);
            }
            if p.apps.codex {
                let codex_id = format!("universal-codex-{id}");
                let _ = state.db.delete_provider("codex", &codex_id);
            }
            if p.apps.gemini {
                let gemini_id = format!("universal-gemini-{id}");
                let _ = state.db.delete_provider("gemini", &gemini_id);
            }
        }

        Ok(true)
    }

    /// 同步统一供应商到各应用
    pub fn sync_universal_to_apps(state: &AppState, id: &str) -> Result<bool, AppError> {
        let provider = state
            .db
            .get_universal_provider(id)?
            .ok_or_else(|| AppError::Message(format!("统一供应商 {id} 不存在")))?;

        // 同步到 Claude
        if let Some(mut claude_provider) = provider.to_claude_provider() {
            // 合并已有配置
            if let Some(existing) = state.db.get_provider_by_id(&claude_provider.id, "claude")? {
                let mut merged = existing.settings_config.clone();
                Self::merge_json(&mut merged, &claude_provider.settings_config);
                claude_provider.settings_config = merged;
                Self::preserve_common_config_profile(&existing, &mut claude_provider);
            } else {
                Self::apply_new_provider_common_config_policy(
                    state,
                    AppType::Claude,
                    &mut claude_provider,
                )?;
            }
            state.db.save_provider("claude", &claude_provider)?;
        } else {
            // 如果禁用了 Claude，删除对应的子供应商
            let claude_id = format!("universal-claude-{id}");
            let _ = state.db.delete_provider("claude", &claude_id);
        }

        // 同步到 Codex
        if let Some(mut codex_provider) = provider.to_codex_provider() {
            // 合并已有配置
            if let Some(existing) = state.db.get_provider_by_id(&codex_provider.id, "codex")? {
                let mut merged = existing.settings_config.clone();
                Self::merge_json(&mut merged, &codex_provider.settings_config);
                codex_provider.settings_config = merged;
                Self::preserve_common_config_profile(&existing, &mut codex_provider);
            } else {
                Self::apply_new_provider_common_config_policy(
                    state,
                    AppType::Codex,
                    &mut codex_provider,
                )?;
            }
            state.db.save_provider("codex", &codex_provider)?;
        } else {
            let codex_id = format!("universal-codex-{id}");
            let _ = state.db.delete_provider("codex", &codex_id);
        }

        // 同步到 Gemini
        if let Some(mut gemini_provider) = provider.to_gemini_provider() {
            // 合并已有配置
            if let Some(existing) = state.db.get_provider_by_id(&gemini_provider.id, "gemini")? {
                let mut merged = existing.settings_config.clone();
                Self::merge_json(&mut merged, &gemini_provider.settings_config);
                gemini_provider.settings_config = merged;
                Self::preserve_common_config_profile(&existing, &mut gemini_provider);
            } else {
                Self::apply_new_provider_common_config_policy(
                    state,
                    AppType::Gemini,
                    &mut gemini_provider,
                )?;
            }
            state.db.save_provider("gemini", &gemini_provider)?;
        } else {
            let gemini_id = format!("universal-gemini-{id}");
            let _ = state.db.delete_provider("gemini", &gemini_id);
        }

        Ok(true)
    }

    fn preserve_common_config_profile(existing: &Provider, generated: &mut Provider) {
        let profile_id = existing
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.clone());
        generated
            .meta
            .get_or_insert_with(Default::default)
            .common_config_profile_id = profile_id;
    }

    /// 递归合并 JSON：base 为底，patch 覆盖同名字段
    fn merge_json(base: &mut serde_json::Value, patch: &serde_json::Value) {
        use serde_json::Value;

        match (base, patch) {
            (Value::Object(base_map), Value::Object(patch_map)) => {
                for (k, v_patch) in patch_map {
                    match base_map.get_mut(k) {
                        Some(v_base) => Self::merge_json(v_base, v_patch),
                        None => {
                            base_map.insert(k.clone(), v_patch.clone());
                        }
                    }
                }
            }
            // 其它类型：直接覆盖
            (base_val, patch_val) => {
                *base_val = patch_val.clone();
            }
        }
    }
}
