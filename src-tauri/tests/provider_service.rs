use serde_json::json;

#[cfg(feature = "test-hooks")]
use k_switch_lib::{configure_codex_atomic_write_faults_for_test, CodexAtomicWriteFault};
#[cfg(feature = "test-hooks")]
use k_switch_lib::{
    configure_common_config_transaction_faults_for_test, CommonConfigTransactionFault,
};
use k_switch_lib::{
    get_claude_settings_path, read_json_file, write_codex_live_atomic, AppError, AppType, McpApps,
    McpServer, MultiAppConfig, NewProviderCommonConfigPolicy, Provider, ProviderMeta,
    ProviderService, UniversalProvider,
};

#[path = "support.rs"]
mod support;
use support::{
    create_test_state, create_test_state_with_config, ensure_test_home, reset_test_fs, test_mutex,
};

fn sanitize_provider_name(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            _ => c,
        })
        .collect::<String>()
        .to_lowercase()
}

fn codex_profile_test_provider(id: &str, profile_id: Option<&str>) -> Provider {
    let mut provider = Provider::with_id(
        id.to_string(),
        format!("Codex {id}"),
        json!({
            "auth": { "OPENAI_API_KEY": format!("synthetic-{id}-key") },
            "config": format!(
                r#"model_provider = "vendor"
model = "base-model"

[model_providers.vendor]
name = "Vendor"
base_url = "https://{id}.invalid/v1"
wire_api = "responses"
requires_openai_auth = true
"#
            )
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: profile_id.map(str::to_string),
        ..ProviderMeta::default()
    });
    provider
}

fn codex_default_model_test_provider(
    id: &str,
    model: Option<&str>,
    profile_id: Option<&str>,
) -> Provider {
    let model = model
        .map(|value| format!("model = {value:?}\n"))
        .unwrap_or_default();
    let mut provider = Provider::with_id(
        id.to_string(),
        format!("Codex {id}"),
        json!({
            "auth": { "OPENAI_API_KEY": format!("synthetic-{id}-key") },
            "config": format!(
                "model_provider = \"custom\"\n{model}\n[model_providers.custom]\nname = \"custom\"\nbase_url = \"https://{id}.invalid/v1\"\nwire_api = \"responses\"\nrequires_openai_auth = true\n"
            )
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: profile_id.map(str::to_string),
        ..ProviderMeta::default()
    });
    provider
}

fn gemini_profile_test_provider(id: &str, profile_id: Option<&str>) -> Provider {
    let mut provider = Provider::with_id(
        id.to_string(),
        format!("Gemini {id}"),
        json!({
            "env": {
                "GEMINI_API_KEY": format!("synthetic-{id}-key"),
                "GEMINI_MODEL": "base-model",
                "GOOGLE_GEMINI_BASE_URL": format!("https://{id}.invalid")
            },
            "config": { "general": { "previewFeatures": true } }
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: profile_id.map(str::to_string),
        ..ProviderMeta::default()
    });
    provider
}

#[test]
fn fresh_database_lists_only_claude_default_common_config_profile() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let profiles = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("list Claude common-config profiles");

    assert_eq!(profiles.len(), 1);
    let profile = &profiles[0];
    assert_eq!(profile.id, "claude-default");
    assert_eq!(profile.name, "default");
    assert!(profile.is_default);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&profile.content)
            .expect("default profile contains valid JSON"),
        json!({ "includeCoAuthoredBy": false })
    );
}

#[test]
fn fresh_database_seeds_independent_codex_and_gemini_common_config_profiles() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let codex_profiles = ProviderService::list_common_config_profiles(&state, AppType::Codex)
        .expect("list Codex common-config profiles");
    // Codex 有两个 default：全局 default + 服务商 default
    assert_eq!(codex_profiles.len(), 2);
    let global_default = codex_profiles
        .iter()
        .find(|p| p.kind == "global")
        .expect("global default exists");
    assert_eq!(global_default.id, "codex-default");
    assert_eq!(global_default.name, "default");
    assert!(global_default.is_default);
    assert!(global_default.content.trim().is_empty());
    let provider_default = codex_profiles
        .iter()
        .find(|p| p.kind == "provider")
        .expect("provider default exists");
    assert_eq!(provider_default.id, "codex-provider-default");
    assert_eq!(provider_default.name, "default");
    assert!(provider_default.is_default);

    let gemini_profiles = ProviderService::list_common_config_profiles(&state, AppType::Gemini)
        .expect("list Gemini common-config profiles");
    assert_eq!(gemini_profiles.len(), 1);
    assert_eq!(gemini_profiles[0].id, "gemini-default");
    assert_eq!(gemini_profiles[0].name, "default");
    assert!(gemini_profiles[0].is_default);
    assert_eq!(gemini_profiles[0].content, "{}");
}

#[test]
fn codex_default_model_defaults_trims_and_rejects_blank_values() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    assert_eq!(
        ProviderService::get_codex_default_model(&state).expect("load default Codex model"),
        "gpt-6-astra"
    );
    assert_eq!(
        ProviderService::set_codex_default_model(&state, "  custom-global-model  ")
            .expect("save trimmed Codex model"),
        "custom-global-model"
    );
    assert_eq!(
        ProviderService::get_codex_default_model(&state).expect("reload Codex model"),
        "custom-global-model"
    );

    ProviderService::set_codex_default_model(&state, " \t\r\n ")
        .expect_err("blank Codex default model must be rejected");
    assert_eq!(
        ProviderService::get_codex_default_model(&state)
            .expect("blank save must keep the previous model"),
        "custom-global-model"
    );
}

#[test]
fn changing_codex_default_model_updates_a_current_provider_without_a_model() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let provider = codex_default_model_test_provider("global-model-current", None, None);

    ProviderService::add(&state, AppType::Codex, provider, false)
        .expect("add current Codex provider");
    ProviderService::set_codex_default_model(&state, "next-global-model")
        .expect("change global Codex model");

    let config_text = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("read updated Codex config.toml");
    let config: toml::Value = toml::from_str(&config_text).expect("parse updated config.toml");
    assert_eq!(
        config.get("model").and_then(toml::Value::as_str),
        Some("next-global-model")
    );
    assert_eq!(
        config
            .get("model_providers")
            .and_then(|providers| providers.get("custom"))
            .and_then(|provider| provider.get("name"))
            .and_then(toml::Value::as_str),
        Some("custom"),
        "changing the global model must preserve the provider definition"
    );
    let auth: serde_json::Value = read_json_file(&k_switch_lib::get_codex_auth_path())
        .expect("read unchanged Codex auth.json");
    assert_eq!(
        auth.get("OPENAI_API_KEY")
            .and_then(serde_json::Value::as_str),
        Some("synthetic-global-model-current-key")
    );
}

#[test]
fn explicit_codex_provider_and_profile_models_override_the_global_default() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let provider =
        codex_default_model_test_provider("explicit-model-current", Some("provider-model"), None);
    ProviderService::add(&state, AppType::Codex, provider, false)
        .expect("add explicit-model provider");
    let provider_live =
        std::fs::read(k_switch_lib::get_codex_config_path()).expect("read provider-model config");

    ProviderService::set_codex_default_model(&state, "ignored-global-model")
        .expect("save global model behind provider override");
    assert_eq!(
        std::fs::read(k_switch_lib::get_codex_config_path())
            .expect("read unchanged provider-model config"),
        provider_live
    );

    let profile = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile.id,
        &profile.name,
        "model = \"profile-model\"\n",
    )
    .expect("save profile model");
    let profiled =
        codex_default_model_test_provider("profile-model-current", None, Some(&profile.id));
    ProviderService::add(&state, AppType::Codex, profiled, false)
        .expect("add profiled Codex provider");
    ProviderService::switch(&state, AppType::Codex, "profile-model-current")
        .expect("switch to profiled Codex provider");
    let profile_live =
        std::fs::read(k_switch_lib::get_codex_config_path()).expect("read profile-model config");

    ProviderService::set_codex_default_model(&state, "another-ignored-global-model")
        .expect("save global model behind profile override");
    assert_eq!(
        std::fs::read(k_switch_lib::get_codex_config_path())
            .expect("read unchanged profile-model config"),
        profile_live
    );
}

#[cfg(feature = "test-hooks")]
#[test]
fn codex_default_model_write_failure_restores_setting_auth_and_config() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    ProviderService::set_codex_default_model(&state, "stable-global-model")
        .expect("seed stable global model");
    let provider = codex_default_model_test_provider("global-model-rollback", None, None);
    ProviderService::add(&state, AppType::Codex, provider, false)
        .expect("add current Codex provider");
    let stable_auth =
        std::fs::read(k_switch_lib::get_codex_auth_path()).expect("read stable auth.json");
    let stable_config =
        std::fs::read(k_switch_lib::get_codex_config_path()).expect("read stable config.toml");

    configure_codex_atomic_write_faults_for_test(&[CodexAtomicWriteFault::ConfigWrite]);
    let error = ProviderService::set_codex_default_model(&state, "failed-global-model")
        .expect_err("injected config write failure must abort the setting update");
    configure_codex_atomic_write_faults_for_test(&[]);

    assert!(!error
        .to_string()
        .contains("synthetic-global-model-rollback-key"));
    assert_eq!(
        state
            .db
            .get_setting("codex_default_model_v1")
            .expect("reload stored global model")
            .as_deref(),
        Some("stable-global-model")
    );
    assert_eq!(
        std::fs::read(k_switch_lib::get_codex_auth_path()).expect("read restored auth.json"),
        stable_auth
    );
    assert_eq!(
        std::fs::read(k_switch_lib::get_codex_config_path()).expect("read restored config.toml"),
        stable_config
    );
}

#[test]
fn common_config_profiles_reject_cross_application_references() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let mut provider = Provider::with_id(
        "cross-app-provider".to_string(),
        "Cross App".to_string(),
        json!({"config": ""}),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some("gemini-default".to_string()),
        ..ProviderMeta::default()
    });

    ProviderService::add(&state, AppType::Codex, provider, false)
        .expect_err("Codex must not accept a Gemini profile reference");
}

#[test]
fn new_provider_common_config_policy_defaults_to_each_app_default_profile() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let policy = ProviderService::get_new_provider_common_config_policy(&state)
        .expect("load new-provider common-config policy");

    assert!(policy.enabled);
    assert_eq!(policy.claude_profile_id, "claude-default");
    assert_eq!(policy.codex_profile_id, "codex-default");
    assert_eq!(policy.gemini_profile_id, "gemini-default");
}

#[test]
fn new_provider_common_config_policy_validates_app_specific_profile_references() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let policy = NewProviderCommonConfigPolicy {
        enabled: true,
        claude_profile_id: "codex-default".to_string(),
        codex_profile_id: "codex-default".to_string(),
        gemini_profile_id: "gemini-default".to_string(),
    };

    ProviderService::save_new_provider_common_config_policy(&state, policy)
        .expect_err("cross-application policy reference must be rejected");

    let stored = ProviderService::get_new_provider_common_config_policy(&state)
        .expect("reload unchanged policy");
    assert_eq!(stored.claude_profile_id, "claude-default");
}

#[test]
fn applying_new_provider_common_config_policy_is_prospective_and_respects_disabled_state() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let selected = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create selected Codex profile");
    let selected_id = selected.id.clone();
    ProviderService::save_new_provider_common_config_policy(
        &state,
        NewProviderCommonConfigPolicy {
            enabled: true,
            claude_profile_id: "claude-default".to_string(),
            codex_profile_id: selected_id.clone(),
            gemini_profile_id: "gemini-default".to_string(),
        },
    )
    .expect("save enabled policy");

    let mut first = codex_profile_test_provider("policy-first", None);
    ProviderService::apply_new_provider_common_config_policy(&state, AppType::Codex, &mut first)
        .expect("apply enabled policy");
    assert_eq!(
        first
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some(selected.id.as_str())
    );

    ProviderService::save_new_provider_common_config_policy(
        &state,
        NewProviderCommonConfigPolicy {
            enabled: false,
            claude_profile_id: "claude-default".to_string(),
            codex_profile_id: selected_id.clone(),
            gemini_profile_id: "gemini-default".to_string(),
        },
    )
    .expect("disable policy");
    let mut second = codex_profile_test_provider("policy-second", Some("codex-default"));
    ProviderService::apply_new_provider_common_config_policy(&state, AppType::Codex, &mut second)
        .expect("apply disabled policy");
    assert_eq!(
        second
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        None
    );

    assert_eq!(
        first
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some(selected_id.as_str())
    );
}

#[test]
fn universal_provider_first_expansion_uses_each_apps_selected_profile() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let claude_profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create Claude profile");
    let codex_profile = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile");
    let gemini_profile = ProviderService::create_common_config_profile(&state, AppType::Gemini)
        .expect("create Gemini profile");
    ProviderService::save_new_provider_common_config_policy(
        &state,
        NewProviderCommonConfigPolicy {
            enabled: true,
            claude_profile_id: claude_profile.id.clone(),
            codex_profile_id: codex_profile.id.clone(),
            gemini_profile_id: gemini_profile.id.clone(),
        },
    )
    .expect("select app-specific profiles");

    let mut universal = UniversalProvider::new(
        "all-apps".to_string(),
        "All Apps".to_string(),
        "custom".to_string(),
        "https://all-apps.invalid".to_string(),
        "synthetic-all-apps-key".to_string(),
    );
    universal.apps.claude = true;
    universal.apps.codex = true;
    universal.apps.gemini = true;
    ProviderService::upsert_universal(&state, universal).expect("save universal provider");
    ProviderService::sync_universal_to_apps(&state, "all-apps").expect("expand universal provider");

    for (app_type, provider_id, profile_id) in [
        (
            AppType::Claude,
            "universal-claude-all-apps",
            claude_profile.id.as_str(),
        ),
        (
            AppType::Codex,
            "universal-codex-all-apps",
            codex_profile.id.as_str(),
        ),
        (
            AppType::Gemini,
            "universal-gemini-all-apps",
            gemini_profile.id.as_str(),
        ),
    ] {
        let generated = state
            .db
            .get_provider_by_id(provider_id, app_type.as_str())
            .expect("read generated provider")
            .expect("generated provider exists");
        assert_eq!(
            generated
                .meta
                .as_ref()
                .and_then(|meta| meta.common_config_profile_id.as_deref()),
            Some(profile_id)
        );
    }
}

#[test]
fn universal_provider_resync_preserves_profile_reference_and_refreshes_metadata() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let mut universal = UniversalProvider::new(
        "shared-vendor".to_string(),
        "Shared Vendor".to_string(),
        "custom".to_string(),
        "https://first.invalid".to_string(),
        "synthetic-universal-key".to_string(),
    );
    universal.apps.claude = true;
    universal.meta = Some(ProviderMeta {
        endpoint_auto_select: Some(true),
        ..ProviderMeta::default()
    });
    ProviderService::upsert_universal(&state, universal.clone()).expect("save universal provider");
    ProviderService::sync_universal_to_apps(&state, &universal.id)
        .expect("create generated provider");

    let generated_id = "universal-claude-shared-vendor";
    let generated = state
        .db
        .get_provider_by_id(generated_id, AppType::Claude.as_str())
        .expect("read generated provider")
        .expect("generated provider exists");
    assert_eq!(
        generated
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some("claude-default"),
        "a newly expanded universal provider should use the creation policy"
    );
    let mut generated = generated;
    let retained_profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create retained profile");
    generated
        .meta
        .get_or_insert_with(Default::default)
        .common_config_profile_id = Some(retained_profile.id.clone());
    state
        .db
        .save_provider(AppType::Claude.as_str(), &generated)
        .expect("attach generated provider profile");

    universal.base_url = "https://second.invalid".to_string();
    universal.meta = Some(ProviderMeta {
        endpoint_auto_select: Some(false),
        is_full_url: Some(true),
        ..ProviderMeta::default()
    });
    ProviderService::upsert_universal(&state, universal.clone())
        .expect("update universal provider");
    ProviderService::sync_universal_to_apps(&state, &universal.id)
        .expect("resync generated provider");

    let updated = state
        .db
        .get_provider_by_id(generated_id, AppType::Claude.as_str())
        .expect("read updated generated provider")
        .expect("updated generated provider exists");
    let meta = updated.meta.expect("generated metadata");
    assert_eq!(
        meta.common_config_profile_id.as_deref(),
        Some(retained_profile.id.as_str()),
        "resync keeps the existing generated provider's profile relationship"
    );
    assert_eq!(meta.endpoint_auto_select, Some(false));
    assert_eq!(meta.is_full_url, Some(true));
}

#[test]
fn json_provider_migration_preserves_common_config_profile_reference() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("Claude manager");
    let mut provider = Provider::with_id(
        "migrated-profile-provider".to_string(),
        "Migrated profile provider".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-migration-token",
                "ANTHROPIC_BASE_URL": "https://migration.invalid"
            }
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some("claude-default".to_string()),
        ..ProviderMeta::default()
    });
    manager.current = provider.id.clone();
    manager.providers.insert(provider.id.clone(), provider);

    let state = create_test_state_with_config(&config).expect("migrate provider config");
    let migrated = state
        .db
        .get_provider_by_id("migrated-profile-provider", AppType::Claude.as_str())
        .expect("read migrated provider")
        .expect("migrated provider exists");
    assert_eq!(
        migrated
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some("claude-default"),
        "provider profile references must survive the SQLite migration"
    );
}

#[test]
fn creating_claude_common_config_profiles_uses_deterministic_names_and_stable_ids() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let first = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create first Claude profile");
    let second = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create second Claude profile");

    assert_eq!(first.name, "new-config");
    assert_eq!(second.name, "new-config-2");
    assert_ne!(first.id, second.id);
    assert_ne!(first.id, first.name);
    assert_eq!(first.content, "{}");
    let profiles = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("reload Claude profiles");
    assert!(profiles.iter().any(|profile| profile.id == first.id));
    assert!(profiles.iter().any(|profile| profile.id == second.id));
}

#[test]
fn creating_codex_and_gemini_common_config_profiles_uses_format_defaults() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let codex = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile");
    assert_eq!(codex.name, "new-config");
    assert!(codex.content.trim().is_empty());

    let gemini = ProviderService::create_common_config_profile(&state, AppType::Gemini)
        .expect("create Gemini profile");
    assert_eq!(gemini.name, "new-config");
    assert_eq!(gemini.content, "{}");

    ProviderService::delete_common_config_profile(&state, AppType::Codex, &codex.id)
        .expect("delete Codex profile");
    ProviderService::delete_common_config_profile(&state, AppType::Gemini, &gemini.id)
        .expect("delete Gemini profile");
}

#[test]
fn renaming_claude_common_config_profiles_preserves_ids_and_rejects_reserved_names() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let default = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("list profiles")
        .remove(0);
    let first = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create first profile");
    let second = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create second profile");

    let renamed = ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &first.id,
        "Shared",
        "{}",
    )
    .expect("rename ordinary profile");
    assert_eq!(renamed.id, first.id);
    assert_eq!(renamed.name, "Shared");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &default.id,
        "renamed-default",
        &default.content,
    )
    .expect_err("default profile name is immutable");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &second.id,
        "sHaReD",
        "{}",
    )
    .expect_err("profile names are case-insensitively unique");

    let profiles = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("reload profiles after rejected renames");
    assert_eq!(
        profiles
            .iter()
            .find(|profile| profile.id == default.id)
            .expect("default remains")
            .name,
        "default"
    );
    assert_eq!(
        profiles
            .iter()
            .find(|profile| profile.id == second.id)
            .expect("second remains")
            .name,
        second.name
    );
}

#[test]
fn claude_provider_profile_reference_survives_profile_rename() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    let mut provider = Provider::with_id(
        "referencing-provider".to_string(),
        "Referencing Provider".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-reference-token",
                "ANTHROPIC_BASE_URL": "https://reference.invalid"
            }
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect("add referencing provider");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        "Renamed",
        "{}",
    )
    .expect("rename referenced profile");

    let providers = ProviderService::list(&state, AppType::Claude).expect("reload providers");
    assert_eq!(
        providers
            .get("referencing-provider")
            .and_then(|provider| provider.meta.as_ref())
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some(profile.id.as_str())
    );
}

#[test]
fn deleting_claude_common_config_profiles_enforces_reference_guards() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let default = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("list profiles")
        .remove(0);
    let provider_profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create provider profile");
    let policy_profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create policy profile");
    let unused_profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create unused profile");
    let mut provider = Provider::with_id(
        "delete-guard-provider".to_string(),
        "Delete Guard".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-delete-token",
                "ANTHROPIC_BASE_URL": "https://delete.invalid"
            }
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(provider_profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect("add referencing provider");
    state
        .db
        .set_setting(
            "new_provider_common_config_profile_claude",
            &policy_profile.id,
        )
        .expect("set future creation-policy reference");

    ProviderService::delete_common_config_profile(&state, AppType::Claude, &default.id)
        .expect_err("default cannot be deleted");
    ProviderService::delete_common_config_profile(&state, AppType::Claude, &provider_profile.id)
        .expect_err("provider-referenced profile cannot be deleted");
    ProviderService::delete_common_config_profile(&state, AppType::Claude, &policy_profile.id)
        .expect_err("creation-policy profile cannot be deleted");
    ProviderService::delete_common_config_profile(&state, AppType::Claude, &unused_profile.id)
        .expect("delete unused profile");

    let profiles = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("reload profiles");
    assert!(!profiles
        .iter()
        .any(|profile| profile.id == unused_profile.id));
}

#[test]
fn claude_profile_derives_live_settings_without_mutating_provider_base() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    let profile_content = json!({
        "includeCoAuthoredBy": false,
        "env": { "ANTHROPIC_MODEL": "profile-model" },
        "permissions": {
            "allow": ["profile-tool"],
            "nested": { "override": "profile", "added": true }
        },
        "scalar": 7,
        "nullable": null
    });
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        &serde_json::to_string(&profile_content).expect("serialize profile"),
    )
    .expect("save profile");
    let base = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "synthetic-merge-token",
            "ANTHROPIC_BASE_URL": "https://merge.invalid",
            "ANTHROPIC_MODEL": "base-model"
        },
        "permissions": {
            "allow": ["base-tool"],
            "nested": { "keep": "base", "override": "base" }
        },
        "scalar": "base",
        "nullable": "base"
    });
    let mut provider = Provider::with_id(
        "merge-provider".to_string(),
        "Merge Provider".to_string(),
        base.clone(),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });

    ProviderService::add(&state, AppType::Claude, provider, true).expect("add profiled provider");

    let live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read Claude live settings");
    assert_eq!(live["includeCoAuthoredBy"], false);
    assert_eq!(live["env"]["ANTHROPIC_MODEL"], "profile-model");
    assert_eq!(live["permissions"]["allow"], json!(["profile-tool"]));
    assert_eq!(live["permissions"]["nested"]["keep"], "base");
    assert_eq!(live["permissions"]["nested"]["override"], "profile");
    assert_eq!(live["permissions"]["nested"]["added"], true);
    assert_eq!(live["scalar"], 7);
    assert!(live["nullable"].is_null());
    let stored = ProviderService::list(&state, AppType::Claude)
        .expect("reload providers")
        .swap_remove("merge-provider")
        .expect("stored provider");
    assert_eq!(
        stored.settings_config["permissions"]["allow"],
        base["permissions"]["allow"]
    );
    assert_eq!(stored.settings_config["scalar"], "base");
    assert_eq!(stored.settings_config["nullable"], "base");
    assert!(stored.settings_config.get("includeCoAuthoredBy").is_none());
}

#[test]
fn claude_profile_validation_rejects_sensitive_paths_without_echoing_values() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    const SENTINEL: &str = "DO-NOT-ECHO-SENSITIVE-VALUE";
    // 硬性拒绝只保留声明的路由路径；「名字像密钥」的未知命名空间降为可忽略警告
    let rejected = [
        (
            "env.ANTHROPIC_AUTH_TOKEN",
            json!({ "env": { "ANTHROPIC_AUTH_TOKEN": SENTINEL } }),
        ),
        (
            "env.ANTHROPIC_BASE_URL",
            json!({ "env": { "ANTHROPIC_BASE_URL": SENTINEL } }),
        ),
        ("apiKeyHelper", json!({ "apiKeyHelper": SENTINEL })),
    ];
    for (expected_path, content) in rejected {
        let error = ProviderService::save_common_config_profile(
            &state,
            AppType::Claude,
            &profile.id,
            &profile.name,
            &serde_json::to_string(&content).expect("serialize rejected profile"),
        )
        .expect_err("sensitive profile field must be rejected");
        let message = error.to_string();
        assert!(
            message.contains(expected_path),
            "error should identify only the rejected path: {message}"
        );
        assert!(!message.contains(SENTINEL));
    }

    // 这些只警告，仍可保存
    for warned in [
        json!({ "security": { "clientSecret": SENTINEL } }),
        json!({ "transport": { "baseUrl": SENTINEL } }),
        json!({ "tls": { "privateKey": SENTINEL } }),
    ] {
        ProviderService::save_common_config_profile(
            &state,
            AppType::Claude,
            &profile.id,
            &profile.name,
            &serde_json::to_string(&warned).expect("serialize warned profile"),
        )
        .expect("secret-looking names in unknown namespaces must remain saveable");
    }

    let allowed = json!({
        "env": {
            "CLAUDE_CODE_MAX_OUTPUT_TOKENS": 8192,
            "ANTHROPIC_MODEL": "general-model",
            "ANTHROPIC_DEFAULT_FABLE_MODEL": "fable-model",
            "ANTHROPIC_DEFAULT_OPUS_MODEL": "opus-model",
            "ANTHROPIC_DEFAULT_SONNET_MODEL": "sonnet-model",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL": "haiku-model"
        }
    });
    let saved = ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        &serde_json::to_string(&allowed).expect("serialize allowed profile"),
    )
    .expect("token counts and explicit runtime models are allowed");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&saved.content).expect("parse saved profile"),
        allowed
    );
}

#[test]
fn claude_profile_validation_rejects_private_key_material_under_neutral_paths() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    let content = json!({
        "tls": {
            "certificate": "-----BEGIN PRIVATE KEY-----\nSYNTHETIC-PRIVATE-MATERIAL\n-----END PRIVATE KEY-----"
        }
    });

    let error = ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        &serde_json::to_string(&content).expect("serialize profile"),
    )
    .expect_err("private-key material must be rejected regardless of field name");

    let message = error.to_string();
    assert!(message.contains("tls.certificate"));
    assert!(!message.contains("BEGIN PRIVATE KEY"));
    assert!(!message.contains("SYNTHETIC-PRIVATE-MATERIAL"));
}

#[test]
fn codex_and_gemini_profiles_validate_format_and_sensitive_paths() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    const SENTINEL: &str = "DO-NOT-ECHO-CODEX-SECRET";

    let codex = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile");
    // 只有声明的路由路径是硬性错误；其余「名字像密钥」的字段降为可忽略警告
    let codex_rejected = [
        (
            "model_providers",
            format!("model_providers = \"{SENTINEL}\""),
        ),
        ("model_provider", format!("model_provider = \"{SENTINEL}\"")),
    ];
    for (expected_path, content) in codex_rejected {
        let error = ProviderService::save_common_config_profile(
            &state,
            AppType::Codex,
            &codex.id,
            &codex.name,
            &content,
        )
        .expect_err("Codex profile must reject provider-owned fields");
        let message = error.to_string();
        assert!(message.contains(expected_path), "missing path: {message}");
        assert!(!message.contains(SENTINEL));
    }

    let codex_allowed = r#"model = "gpt-5.6-sol"
model_reasoning_effort = "high"
max_output_tokens = 8192
"#;
    let saved_codex = ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &codex.id,
        &codex.name,
        codex_allowed,
    )
    .expect("Codex model and token-count fields are allowed");
    assert!(saved_codex.content.contains("model = \"gpt-5.6-sol\""));

    let gemini = ProviderService::create_common_config_profile(&state, AppType::Gemini)
        .expect("create Gemini profile");
    let gemini_content = serde_json::json!({
        "GEMINI_API_KEY": SENTINEL,
        "GEMINI_MODEL": "gemini-3-pro"
    });
    let error = ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &gemini.id,
        &gemini.name,
        &serde_json::to_string(&gemini_content).expect("serialize Gemini profile"),
    )
    .expect_err("Gemini profile must reject API keys");
    let message = error.to_string();
    assert!(message.contains("GEMINI_API_KEY"));
    assert!(!message.contains(SENTINEL));

    let saved_gemini = ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &gemini.id,
        &gemini.name,
        r#"{"GEMINI_MODEL":"gemini-3-pro"}"#,
    )
    .expect("Gemini model override is allowed");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&saved_gemini.content)
            .expect("saved Gemini JSON"),
        serde_json::json!({"GEMINI_MODEL": "gemini-3-pro"})
    );
    ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &gemini.id,
        &gemini.name,
        r#"{"NESTED":{"VALUE":"not-an-env-value"}}"#,
    )
    .expect_err("Gemini profiles must contain only string environment values");
}

#[test]
fn saving_current_codex_profile_updates_live_pair_without_mutating_provider_base() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let profile = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile.id,
        &profile.name,
        "model = \"profile-v1\"\nmodel_reasoning_effort = \"medium\"\n",
    )
    .expect("seed Codex profile");

    let base_config = r#"model_provider = "vendor"
model = "base-model"
model_reasoning_effort = "low"

[model_providers.vendor]
name = "Vendor"
base_url = "https://vendor.invalid/v1"
wire_api = "responses"
requires_openai_auth = true
"#;
    let mut provider = Provider::with_id(
        "profiled-codex".to_string(),
        "Profiled Codex".to_string(),
        json!({
            "auth": { "OPENAI_API_KEY": "synthetic-codex-key" },
            "config": base_config
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Codex, provider, true)
        .expect("add current profiled Codex provider");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile.id,
        &profile.name,
        "model = \"profile-v2\"\nmodel_reasoning_effort = \"high\"\n",
    )
    .expect("save current Codex profile");

    let live_auth: serde_json::Value =
        read_json_file(&k_switch_lib::get_codex_auth_path()).expect("read Codex auth.json");
    assert_eq!(live_auth["OPENAI_API_KEY"], "synthetic-codex-key");
    let live_config = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("read Codex config.toml");
    assert!(live_config.contains("model = \"profile-v2\""));
    assert!(live_config.contains("model_reasoning_effort = \"high\""));
    assert!(live_config.contains("[model_providers.vendor]"));

    let stored = ProviderService::list(&state, AppType::Codex)
        .expect("reload Codex providers")
        .swap_remove("profiled-codex")
        .expect("stored Codex provider");
    assert_eq!(stored.settings_config["config"], base_config);
}

#[test]
fn saving_current_gemini_profile_updates_env_without_mutating_provider_base() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let profile = ProviderService::create_common_config_profile(&state, AppType::Gemini)
        .expect("create Gemini profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &profile.id,
        &profile.name,
        r#"{"GEMINI_MODEL":"gemini-profile-v1","GEMINI_DISABLE_AUTOUPDATE":"1"}"#,
    )
    .expect("seed Gemini profile");

    let mut provider = Provider::with_id(
        "profiled-gemini".to_string(),
        "Profiled Gemini".to_string(),
        json!({
            "env": {
                "GEMINI_API_KEY": "synthetic-gemini-key",
                "GEMINI_MODEL": "base-model",
                "GOOGLE_GEMINI_BASE_URL": "https://gemini.invalid"
            },
            "config": {}
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Gemini, provider, true)
        .expect("add current profiled Gemini provider");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &profile.id,
        &profile.name,
        r#"{"GEMINI_MODEL":"gemini-profile-v2","GEMINI_DISABLE_AUTOUPDATE":"1"}"#,
    )
    .expect("save current Gemini profile");

    let env_path = home.join(".gemini").join(".env");
    let live_env = std::fs::read_to_string(&env_path).expect("read Gemini .env");
    assert!(live_env.contains("GEMINI_API_KEY=synthetic-gemini-key"));
    assert!(live_env.contains("GEMINI_MODEL=gemini-profile-v2"));
    assert!(live_env.contains("GEMINI_DISABLE_AUTOUPDATE=1"));

    let stored = ProviderService::list(&state, AppType::Gemini)
        .expect("reload Gemini providers")
        .swap_remove("profiled-gemini")
        .expect("stored Gemini provider");
    assert_eq!(stored.settings_config["env"]["GEMINI_MODEL"], "base-model");
    assert_eq!(
        stored.settings_config["env"]["GEMINI_API_KEY"],
        "synthetic-gemini-key"
    );
}

#[test]
fn changing_codex_profile_reference_switches_then_detaches_effective_toml() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile_a = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile A");
    let profile_b = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile B");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile_a.id,
        "A",
        "model = \"profile-a\"\n[features]\na_only = true\n",
    )
    .expect("save Codex profile A");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile_b.id,
        "B",
        "model = \"profile-b\"\n[features]\nb_only = true\n",
    )
    .expect("save Codex profile B");
    ProviderService::add(
        &state,
        AppType::Codex,
        codex_profile_test_provider("codex-reference-change", Some(&profile_a.id)),
        true,
    )
    .expect("add current Codex provider with A");

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Codex,
        "codex-reference-change",
        Some(&profile_b.id),
    )
    .expect("switch Codex provider from A to B");
    let live_b = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("read Codex config with B");
    assert!(live_b.contains("model = \"profile-b\""));
    assert!(live_b.contains("b_only = true"));
    assert!(!live_b.contains("a_only = true"));

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Codex,
        "codex-reference-change",
        None,
    )
    .expect("detach Codex profile B");
    let detached = ProviderService::list(&state, AppType::Codex)
        .expect("reload detached Codex provider")
        .swap_remove("codex-reference-change")
        .expect("detached Codex provider remains");
    let detached_config = detached.settings_config["config"]
        .as_str()
        .expect("detached Codex TOML");
    assert!(detached_config.contains("model = \"profile-b\""));
    assert!(detached_config.contains("b_only = true"));
    assert!(detached_config.contains("[model_providers.vendor]"));
    assert_eq!(
        detached
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        None
    );

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Codex,
        "codex-reference-change",
        Some(&profile_a.id),
    )
    .expect("select Codex profile A after detach");
    let live_a = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("read Codex config with A after detach");
    assert!(live_a.contains("model = \"profile-a\""));
    assert!(live_a.contains("a_only = true"));
    assert!(live_a.contains("b_only = true"));
}

#[test]
fn changing_gemini_profile_reference_switches_then_detaches_effective_env() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile_a = ProviderService::create_common_config_profile(&state, AppType::Gemini)
        .expect("create Gemini profile A");
    let profile_b = ProviderService::create_common_config_profile(&state, AppType::Gemini)
        .expect("create Gemini profile B");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &profile_a.id,
        "A",
        r#"{"GEMINI_MODEL":"profile-a","PROFILE_A_ONLY":"1"}"#,
    )
    .expect("save Gemini profile A");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &profile_b.id,
        "B",
        r#"{"GEMINI_MODEL":"profile-b","PROFILE_B_ONLY":"1"}"#,
    )
    .expect("save Gemini profile B");
    ProviderService::add(
        &state,
        AppType::Gemini,
        gemini_profile_test_provider("gemini-reference-change", Some(&profile_a.id)),
        true,
    )
    .expect("add current Gemini provider with A");
    let env_path = home.join(".gemini").join(".env");

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Gemini,
        "gemini-reference-change",
        Some(&profile_b.id),
    )
    .expect("switch Gemini provider from A to B");
    let live_b = std::fs::read_to_string(&env_path).expect("read Gemini env with B");
    assert!(live_b.contains("GEMINI_MODEL=profile-b"));
    assert!(live_b.contains("PROFILE_B_ONLY=1"));
    assert!(!live_b.contains("PROFILE_A_ONLY=1"));

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Gemini,
        "gemini-reference-change",
        None,
    )
    .expect("detach Gemini profile B");
    let detached = ProviderService::list(&state, AppType::Gemini)
        .expect("reload detached Gemini provider")
        .swap_remove("gemini-reference-change")
        .expect("detached Gemini provider remains");
    assert_eq!(detached.settings_config["env"]["GEMINI_MODEL"], "profile-b");
    assert_eq!(detached.settings_config["env"]["PROFILE_B_ONLY"], "1");
    assert_eq!(
        detached
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        None
    );

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Gemini,
        "gemini-reference-change",
        Some(&profile_a.id),
    )
    .expect("select Gemini profile A after detach");
    let live_a = std::fs::read_to_string(&env_path).expect("read Gemini env with A after detach");
    assert!(live_a.contains("GEMINI_MODEL=profile-a"));
    assert!(live_a.contains("PROFILE_A_ONLY=1"));
    assert!(live_a.contains("PROFILE_B_ONLY=1"));
}

#[test]
fn inactive_codex_profile_edit_is_deferred_until_provider_switch() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    ProviderService::add(
        &state,
        AppType::Codex,
        codex_profile_test_provider("codex-current", None),
        true,
    )
    .expect("add current Codex provider");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create inactive Codex profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile.id,
        &profile.name,
        "model = \"inactive-old\"\n",
    )
    .expect("seed inactive Codex profile");
    ProviderService::add(
        &state,
        AppType::Codex,
        codex_profile_test_provider("codex-inactive", Some(&profile.id)),
        true,
    )
    .expect("add inactive Codex provider");
    let live_before = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("read current Codex config");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile.id,
        &profile.name,
        "model = \"inactive-new\"\n",
    )
    .expect("save inactive Codex profile");
    let live_after = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("read Codex config after inactive edit");
    assert_eq!(live_after, live_before);

    ProviderService::switch(&state, AppType::Codex, "codex-inactive")
        .expect("switch to inactive Codex provider");
    let live_switched = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("read switched Codex config");
    assert!(live_switched.contains("model = \"inactive-new\""));
    let stored = ProviderService::list(&state, AppType::Codex)
        .expect("reload Codex providers")
        .swap_remove("codex-inactive")
        .expect("inactive Codex provider remains");
    assert!(stored.settings_config["config"]
        .as_str()
        .expect("stored Codex TOML")
        .contains("model = \"base-model\""));
}

#[test]
fn inactive_gemini_profile_edit_is_deferred_until_provider_switch() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    ProviderService::add(
        &state,
        AppType::Gemini,
        gemini_profile_test_provider("gemini-current", None),
        true,
    )
    .expect("add current Gemini provider");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Gemini)
        .expect("create inactive Gemini profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &profile.id,
        &profile.name,
        r#"{"GEMINI_MODEL":"inactive-old"}"#,
    )
    .expect("seed inactive Gemini profile");
    ProviderService::add(
        &state,
        AppType::Gemini,
        gemini_profile_test_provider("gemini-inactive", Some(&profile.id)),
        true,
    )
    .expect("add inactive Gemini provider");
    let env_path = home.join(".gemini").join(".env");
    let live_before = std::fs::read_to_string(&env_path).expect("read current Gemini env");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &profile.id,
        &profile.name,
        r#"{"GEMINI_MODEL":"inactive-new"}"#,
    )
    .expect("save inactive Gemini profile");
    let live_after = std::fs::read_to_string(&env_path).expect("read Gemini env after edit");
    assert_eq!(live_after, live_before);

    ProviderService::switch(&state, AppType::Gemini, "gemini-inactive")
        .expect("switch to inactive Gemini provider");
    let live_switched = std::fs::read_to_string(&env_path).expect("read switched Gemini env");
    assert!(live_switched.contains("GEMINI_MODEL=inactive-new"));
    let stored = ProviderService::list(&state, AppType::Gemini)
        .expect("reload Gemini providers")
        .swap_remove("gemini-inactive")
        .expect("inactive Gemini provider remains");
    assert_eq!(stored.settings_config["env"]["GEMINI_MODEL"], "base-model");
}

#[cfg(feature = "test-hooks")]
#[test]
fn current_codex_profile_save_rolls_back_database_and_live_pair_on_failure() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile.id,
        &profile.name,
        "model = \"stable-model\"\n",
    )
    .expect("seed stable Codex profile");
    ProviderService::add(
        &state,
        AppType::Codex,
        codex_profile_test_provider("codex-profile-rollback", Some(&profile.id)),
        true,
    )
    .expect("add current Codex provider");
    let stable_auth =
        std::fs::read(k_switch_lib::get_codex_auth_path()).expect("read stable Codex auth");
    let stable_config =
        std::fs::read(k_switch_lib::get_codex_config_path()).expect("read stable Codex config");

    configure_common_config_transaction_faults_for_test(&[
        CommonConfigTransactionFault::AfterLiveWrite,
    ]);
    let result = ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile.id,
        &profile.name,
        "model = \"draft-model\"\n",
    );
    configure_common_config_transaction_faults_for_test(&[]);
    result.expect_err("injected Codex transaction failure must surface");

    let stored = ProviderService::list_common_config_profiles(&state, AppType::Codex)
        .expect("reload Codex profiles")
        .into_iter()
        .find(|candidate| candidate.id == profile.id)
        .expect("Codex profile remains");
    assert!(stored.content.contains("model = \"stable-model\""));
    assert_eq!(
        std::fs::read(k_switch_lib::get_codex_auth_path()).expect("read restored Codex auth"),
        stable_auth
    );
    assert_eq!(
        std::fs::read(k_switch_lib::get_codex_config_path()).expect("read restored Codex config"),
        stable_config
    );
}

#[cfg(feature = "test-hooks")]
#[test]
fn current_gemini_profile_save_rolls_back_database_and_live_files_on_failure() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Gemini)
        .expect("create Gemini profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &profile.id,
        &profile.name,
        r#"{"GEMINI_MODEL":"stable-model"}"#,
    )
    .expect("seed stable Gemini profile");
    ProviderService::add(
        &state,
        AppType::Gemini,
        gemini_profile_test_provider("gemini-profile-rollback", Some(&profile.id)),
        true,
    )
    .expect("add current Gemini provider");
    let env_path = home.join(".gemini").join(".env");
    let settings_path = home.join(".gemini").join("settings.json");
    let stable_env = std::fs::read(&env_path).expect("read stable Gemini env");
    let stable_settings = std::fs::read(&settings_path).expect("read stable Gemini settings");

    configure_common_config_transaction_faults_for_test(&[
        CommonConfigTransactionFault::AfterLiveWrite,
    ]);
    let result = ProviderService::save_common_config_profile(
        &state,
        AppType::Gemini,
        &profile.id,
        &profile.name,
        r#"{"GEMINI_MODEL":"draft-model"}"#,
    );
    configure_common_config_transaction_faults_for_test(&[]);
    result.expect_err("injected Gemini transaction failure must surface");

    let stored = ProviderService::list_common_config_profiles(&state, AppType::Gemini)
        .expect("reload Gemini profiles")
        .into_iter()
        .find(|candidate| candidate.id == profile.id)
        .expect("Gemini profile remains");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&stored.content)
            .expect("parse stored Gemini profile")["GEMINI_MODEL"],
        "stable-model"
    );
    assert_eq!(
        std::fs::read(&env_path).expect("read restored Gemini env"),
        stable_env
    );
    assert_eq!(
        std::fs::read(&settings_path).expect("read restored Gemini settings"),
        stable_settings
    );
}

#[test]
fn saving_current_claude_profile_rewrites_live_and_removed_fields_reveal_base() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "shared": "first", "profileOnly": true }"#,
    )
    .expect("seed profile");
    let mut provider = Provider::with_id(
        "current-profile-provider".to_string(),
        "Current Profile".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-current-token",
                "ANTHROPIC_BASE_URL": "https://current.invalid"
            },
            "shared": "base",
            "baseOnly": true
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true).expect("add current provider");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "shared": "second", "profileOnly": true }"#,
    )
    .expect("save profile used by current provider");
    let live_after_update: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read updated live settings");
    assert_eq!(live_after_update["shared"], "second");
    assert_eq!(live_after_update["profileOnly"], true);
    assert_eq!(live_after_update["baseOnly"], true);

    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "profileOnly": false }"#,
    )
    .expect("remove profile override");
    let live_after_removal: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read live after removal");
    assert_eq!(live_after_removal["shared"], "base");
    assert_eq!(live_after_removal["profileOnly"], false);
    assert_eq!(live_after_removal["baseOnly"], true);
}

#[test]
fn saving_current_claude_profile_preserves_owned_proxy_takeover_and_updates_restore_backup() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "profileValue": "old" }"#,
    )
    .expect("seed profile");
    let mut provider = Provider::with_id(
        "profile-proxy-provider".to_string(),
        "Profile Proxy".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-profile-proxy-token",
                "ANTHROPIC_BASE_URL": "https://profile-proxy.invalid"
            },
            "baseOnly": true
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect("add current profiled provider");
    let restore_config: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read pre-takeover effective config");
    futures::executor::block_on(state.db.save_live_backup(
        "claude",
        &serde_json::to_string(&restore_config).expect("serialize restore config"),
    ))
    .expect("seed restore backup");
    let mut proxy_config = futures::executor::block_on(state.db.get_proxy_config_for_app("claude"))
        .expect("get Claude proxy config");
    proxy_config.enabled = true;
    futures::executor::block_on(state.db.update_proxy_config_for_app(proxy_config))
        .expect("enable Claude takeover");
    let taken_over_live = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "CC_SWITCH_LITE_PROXY_MANAGED",
            "ANTHROPIC_BASE_URL": "http://127.0.0.1:15731"
        },
        "baseOnly": true,
        "profileValue": "old"
    });
    std::fs::write(
        get_claude_settings_path(),
        serde_json::to_string_pretty(&taken_over_live).expect("serialize taken-over live"),
    )
    .expect("seed taken-over live");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "profileValue": "new" }"#,
    )
    .expect("save profile during takeover");

    let live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read taken-over live after save");
    assert_eq!(live["profileValue"], "new");
    assert_eq!(
        live["env"]["ANTHROPIC_AUTH_TOKEN"],
        "CC_SWITCH_LITE_PROXY_MANAGED"
    );
    assert_eq!(live["env"]["ANTHROPIC_BASE_URL"], "http://127.0.0.1:15731");
    let backup = futures::executor::block_on(state.db.get_live_backup("claude"))
        .expect("read restore backup")
        .expect("restore backup remains");
    let backup_value: serde_json::Value =
        serde_json::from_str(&backup.original_config).expect("parse restore backup");
    assert_eq!(backup_value["profileValue"], "new");
    assert_eq!(
        backup_value["env"]["ANTHROPIC_AUTH_TOKEN"],
        "synthetic-profile-proxy-token"
    );
    assert_eq!(
        backup_value["env"]["ANTHROPIC_BASE_URL"],
        "https://profile-proxy.invalid"
    );
}

#[test]
fn changing_claude_profile_reference_distinguishes_direct_switch_from_detach() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile_a = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile A");
    let profile_b = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile B");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_a.id,
        "A",
        r#"{ "shared": "A", "aOnly": true }"#,
    )
    .expect("save profile A");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_b.id,
        "B",
        r#"{ "shared": "B", "bOnly": true }"#,
    )
    .expect("save profile B");
    let mut provider = Provider::with_id(
        "reference-change-provider".to_string(),
        "Reference Change".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-reference-change-token",
                "ANTHROPIC_BASE_URL": "https://reference-change.invalid"
            },
            "shared": "base",
            "baseOnly": true
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile_a.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect("add current provider with A");

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Claude,
        "reference-change-provider",
        Some(&profile_b.id),
    )
    .expect("switch directly from A to B");
    let live_b: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read live B");
    assert_eq!(live_b["shared"], "B");
    assert_eq!(live_b["bOnly"], true);
    assert!(live_b.get("aOnly").is_none());
    let stored_b = ProviderService::list(&state, AppType::Claude)
        .expect("reload B provider")
        .swap_remove("reference-change-provider")
        .expect("stored B provider");
    assert_eq!(stored_b.settings_config["shared"], "base");
    assert!(stored_b.settings_config.get("aOnly").is_none());
    assert!(stored_b.settings_config.get("bOnly").is_none());

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Claude,
        "reference-change-provider",
        None,
    )
    .expect("detach B and materialize effective settings");
    let detached = ProviderService::list(&state, AppType::Claude)
        .expect("reload detached provider")
        .swap_remove("reference-change-provider")
        .expect("detached provider");
    assert_eq!(detached.settings_config["shared"], "B");
    assert_eq!(detached.settings_config["bOnly"], true);
    assert_eq!(
        detached
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        None
    );

    ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Claude,
        "reference-change-provider",
        Some(&profile_a.id),
    )
    .expect("select A after explicit B materialization");
    let live_a_after_detach: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read A after detach");
    assert_eq!(live_a_after_detach["shared"], "A");
    assert_eq!(live_a_after_detach["aOnly"], true);
    assert_eq!(live_a_after_detach["bOnly"], true);
}

#[test]
fn updating_claude_provider_detaches_by_materializing_the_edited_effective_config() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "shared": "profile", "profileOnly": true }"#,
    )
    .expect("save profile");
    let mut provider = Provider::with_id(
        "update-detach-provider".to_string(),
        "Update Detach".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-update-detach-token",
                "ANTHROPIC_BASE_URL": "https://update-detach.invalid"
            },
            "shared": "base",
            "baseOnly": true
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect("add current profiled provider");

    let mut edited = ProviderService::list(&state, AppType::Claude)
        .expect("load provider base")
        .swap_remove("update-detach-provider")
        .expect("provider exists");
    edited.settings_config["editedBase"] = json!(true);
    edited
        .meta
        .as_mut()
        .expect("provider meta")
        .common_config_profile_id = None;
    ProviderService::update(&state, AppType::Claude, None, edited)
        .expect("save provider detach through ordinary update");

    let stored = ProviderService::list(&state, AppType::Claude)
        .expect("reload detached provider")
        .swap_remove("update-detach-provider")
        .expect("detached provider remains");
    assert_eq!(stored.settings_config["shared"], "profile");
    assert_eq!(stored.settings_config["profileOnly"], true);
    assert_eq!(stored.settings_config["baseOnly"], true);
    assert_eq!(stored.settings_config["editedBase"], true);
    assert_eq!(
        stored
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        None
    );
    let live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read detached live settings");
    assert_eq!(live, stored.settings_config);
}

#[test]
fn updating_claude_provider_switches_profiles_without_accumulating_the_previous_profile() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile_a = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile A");
    let profile_b = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile B");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_a.id,
        "A",
        r#"{ "shared": "A", "aOnly": true }"#,
    )
    .expect("save A");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_b.id,
        "B",
        r#"{ "shared": "B", "bOnly": true }"#,
    )
    .expect("save B");
    let mut provider = Provider::with_id(
        "update-switch-provider".to_string(),
        "Update Switch".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-update-switch-token",
                "ANTHROPIC_BASE_URL": "https://update-switch.invalid"
            },
            "shared": "base",
            "baseOnly": true
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile_a.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect("add current provider with A");

    let mut edited = ProviderService::list(&state, AppType::Claude)
        .expect("load provider base")
        .swap_remove("update-switch-provider")
        .expect("provider exists");
    edited.settings_config["editedBase"] = json!(true);
    edited
        .meta
        .as_mut()
        .expect("provider meta")
        .common_config_profile_id = Some(profile_b.id.clone());
    ProviderService::update(&state, AppType::Claude, None, edited)
        .expect("save direct A to B switch through ordinary update");

    let stored = ProviderService::list(&state, AppType::Claude)
        .expect("reload switched provider")
        .swap_remove("update-switch-provider")
        .expect("switched provider remains");
    assert_eq!(stored.settings_config["shared"], "base");
    assert_eq!(stored.settings_config["editedBase"], true);
    assert!(stored.settings_config.get("aOnly").is_none());
    assert!(stored.settings_config.get("bOnly").is_none());
    assert_eq!(
        stored
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some(profile_b.id.as_str())
    );
    let live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read switched live settings");
    assert_eq!(live["shared"], "B");
    assert_eq!(live["bOnly"], true);
    assert_eq!(live["editedBase"], true);
    assert!(live.get("aOnly").is_none());
}

#[test]
fn updating_claude_profile_reference_preserves_owned_proxy_takeover_and_restore_backup() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile_a = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile A");
    let profile_b = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile B");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_a.id,
        "A",
        r#"{ "profileValue": "A", "aOnly": true }"#,
    )
    .expect("save A");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_b.id,
        "B",
        r#"{ "profileValue": "B", "bOnly": true }"#,
    )
    .expect("save B");
    let mut provider = Provider::with_id(
        "reference-proxy-provider".to_string(),
        "Reference Proxy".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-reference-proxy-token",
                "ANTHROPIC_BASE_URL": "https://reference-proxy.invalid"
            },
            "baseOnly": true
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile_a.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect("add current provider with A");
    let restore_config: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read pre-takeover config");
    futures::executor::block_on(state.db.save_live_backup(
        "claude",
        &serde_json::to_string(&restore_config).expect("serialize restore config"),
    ))
    .expect("seed restore backup");
    let mut proxy_config = futures::executor::block_on(state.db.get_proxy_config_for_app("claude"))
        .expect("get Claude proxy config");
    proxy_config.enabled = true;
    futures::executor::block_on(state.db.update_proxy_config_for_app(proxy_config))
        .expect("enable Claude takeover");
    std::fs::write(
        get_claude_settings_path(),
        serde_json::to_string_pretty(&json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "CC_SWITCH_LITE_PROXY_MANAGED",
                "ANTHROPIC_BASE_URL": "http://127.0.0.1:15731"
            },
            "baseOnly": true,
            "profileValue": "A",
            "aOnly": true
        }))
        .expect("serialize taken-over live"),
    )
    .expect("seed taken-over live");

    let mut edited = ProviderService::list(&state, AppType::Claude)
        .expect("load provider base")
        .swap_remove("reference-proxy-provider")
        .expect("provider exists");
    edited.settings_config["editedBase"] = json!(true);
    edited
        .meta
        .as_mut()
        .expect("provider meta")
        .common_config_profile_id = Some(profile_b.id.clone());
    ProviderService::update(&state, AppType::Claude, None, edited)
        .expect("save A to B during takeover");

    let live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read taken-over live after update");
    assert_eq!(live["profileValue"], "B");
    assert_eq!(live["bOnly"], true);
    assert_eq!(live["editedBase"], true);
    assert!(live.get("aOnly").is_none());
    assert_eq!(
        live["env"]["ANTHROPIC_AUTH_TOKEN"],
        "CC_SWITCH_LITE_PROXY_MANAGED"
    );
    assert_eq!(live["env"]["ANTHROPIC_BASE_URL"], "http://127.0.0.1:15731");
    let backup = futures::executor::block_on(state.db.get_live_backup("claude"))
        .expect("read restore backup")
        .expect("restore backup remains");
    let backup_value: serde_json::Value =
        serde_json::from_str(&backup.original_config).expect("parse restore backup");
    assert_eq!(backup_value["profileValue"], "B");
    assert_eq!(backup_value["bOnly"], true);
    assert_eq!(backup_value["editedBase"], true);
    assert!(backup_value.get("aOnly").is_none());
    assert_eq!(
        backup_value["env"]["ANTHROPIC_AUTH_TOKEN"],
        "synthetic-reference-proxy-token"
    );
    assert_eq!(
        backup_value["env"]["ANTHROPIC_BASE_URL"],
        "https://reference-proxy.invalid"
    );
}

#[test]
fn adding_claude_provider_rejects_dangling_profile_reference_before_persisting() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let mut provider = Provider::with_id(
        "dangling-profile-provider".to_string(),
        "Dangling Profile".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-dangling-token",
                "ANTHROPIC_BASE_URL": "https://dangling.invalid"
            }
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some("missing-profile-id".to_string()),
        ..ProviderMeta::default()
    });

    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect_err("dangling profile reference must be rejected");

    assert!(ProviderService::list(&state, AppType::Claude)
        .expect("list providers after rejection")
        .is_empty());
}

#[test]
fn inactive_claude_profile_edit_is_deferred_until_provider_switch() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let current = Provider::with_id(
        "current-provider".to_string(),
        "Current".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-current-deferred-token",
                "ANTHROPIC_BASE_URL": "https://current-deferred.invalid"
            },
            "currentMarker": "unchanged"
        }),
        None,
    );
    ProviderService::add(&state, AppType::Claude, current, true).expect("add current provider");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create inactive profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "deferredValue": "old" }"#,
    )
    .expect("seed inactive profile");
    let mut inactive = Provider::with_id(
        "inactive-provider".to_string(),
        "Inactive".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-inactive-token",
                "ANTHROPIC_BASE_URL": "https://inactive.invalid"
            }
        }),
        None,
    );
    inactive.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, inactive, true).expect("add inactive provider");
    let live_before_edit: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read current live settings");

    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "deferredValue": "new" }"#,
    )
    .expect("save profile referenced only by inactive provider");
    let live_after_edit: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read live after inactive edit");
    assert_eq!(live_after_edit, live_before_edit);

    ProviderService::switch(&state, AppType::Claude, "inactive-provider")
        .expect("switch to inactive provider");
    let live_after_switch: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read live after switch");
    assert_eq!(live_after_switch["deferredValue"], "new");
    let stored = ProviderService::list(&state, AppType::Claude)
        .expect("reload providers")
        .swap_remove("inactive-provider")
        .expect("inactive provider remains");
    assert!(stored.settings_config.get("deferredValue").is_none());
}

#[cfg(feature = "test-hooks")]
#[test]
fn current_claude_profile_save_rolls_back_database_and_live_on_injected_failure() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "transactionValue": "stable" }"#,
    )
    .expect("seed stable profile");
    let mut provider = Provider::with_id(
        "rollback-profile-provider".to_string(),
        "Rollback Profile".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-rollback-token",
                "ANTHROPIC_BASE_URL": "https://rollback.invalid"
            }
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true).expect("add current provider");
    let stable_live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read stable live settings");

    configure_common_config_transaction_faults_for_test(&[
        CommonConfigTransactionFault::AfterLiveWrite,
    ]);
    let result = ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "transactionValue": "draft" }"#,
    );
    configure_common_config_transaction_faults_for_test(&[]);
    result.expect_err("injected transaction failure must surface");

    let stored = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("reload profiles")
        .into_iter()
        .find(|candidate| candidate.id == profile.id)
        .expect("profile remains");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&stored.content).expect("parse stored profile")
            ["transactionValue"],
        "stable"
    );
    let restored_live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read restored live settings");
    assert_eq!(restored_live, stable_live);
}

#[cfg(feature = "test-hooks")]
#[test]
fn current_claude_profile_save_rolls_back_proxy_live_and_restore_backup_on_failure() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "transactionValue": "stable" }"#,
    )
    .expect("seed stable profile");
    let mut provider = Provider::with_id(
        "proxy-rollback-profile-provider".to_string(),
        "Proxy Rollback Profile".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-proxy-rollback-token",
                "ANTHROPIC_BASE_URL": "https://proxy-rollback.invalid"
            },
            "baseOnly": true
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true).expect("add current provider");
    let restore_config: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read restore config");
    let stable_backup = serde_json::to_string(&restore_config).expect("serialize restore config");
    futures::executor::block_on(state.db.save_live_backup("claude", &stable_backup))
        .expect("seed restore backup");
    let mut proxy_config = futures::executor::block_on(state.db.get_proxy_config_for_app("claude"))
        .expect("get Claude proxy config");
    proxy_config.enabled = true;
    futures::executor::block_on(state.db.update_proxy_config_for_app(proxy_config))
        .expect("enable Claude takeover");
    let stable_proxy_live = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "CC_SWITCH_LITE_PROXY_MANAGED",
            "ANTHROPIC_BASE_URL": "http://127.0.0.1:15731"
        },
        "baseOnly": true,
        "transactionValue": "stable"
    });
    std::fs::write(
        get_claude_settings_path(),
        serde_json::to_string_pretty(&stable_proxy_live).expect("serialize proxy live"),
    )
    .expect("seed proxy live");

    configure_common_config_transaction_faults_for_test(&[
        CommonConfigTransactionFault::AfterLiveWrite,
    ]);
    let result = ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile.id,
        &profile.name,
        r#"{ "transactionValue": "draft" }"#,
    );
    configure_common_config_transaction_faults_for_test(&[]);
    result.expect_err("injected proxy transaction failure must surface");

    let stored = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("reload profiles")
        .into_iter()
        .find(|candidate| candidate.id == profile.id)
        .expect("profile remains");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&stored.content).expect("parse stored profile")
            ["transactionValue"],
        "stable"
    );
    let restored_live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read restored proxy live");
    assert_eq!(restored_live, stable_proxy_live);
    let restored_backup = futures::executor::block_on(state.db.get_live_backup("claude"))
        .expect("read restored backup")
        .expect("restore backup remains");
    assert_eq!(restored_backup.original_config, stable_backup);
}

#[cfg(feature = "test-hooks")]
#[test]
fn current_claude_profile_reference_change_rolls_back_on_injected_failure() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile_a = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile A");
    let profile_b = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile B");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_a.id,
        "A",
        r#"{ "referenceValue": "A" }"#,
    )
    .expect("save A");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_b.id,
        "B",
        r#"{ "referenceValue": "B" }"#,
    )
    .expect("save B");
    let mut provider = Provider::with_id(
        "reference-rollback-provider".to_string(),
        "Reference Rollback".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-reference-rollback-token",
                "ANTHROPIC_BASE_URL": "https://reference-rollback.invalid"
            }
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile_a.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true).expect("add current provider");
    let stable_live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read stable A live");

    configure_common_config_transaction_faults_for_test(&[
        CommonConfigTransactionFault::AfterLiveWrite,
    ]);
    let result = ProviderService::set_provider_common_config_profile(
        &state,
        AppType::Claude,
        "reference-rollback-provider",
        Some(&profile_b.id),
    );
    configure_common_config_transaction_faults_for_test(&[]);
    result.expect_err("injected reference transaction failure must surface");

    let stored = ProviderService::list(&state, AppType::Claude)
        .expect("reload provider")
        .swap_remove("reference-rollback-provider")
        .expect("provider remains");
    assert_eq!(
        stored
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some(profile_a.id.as_str())
    );
    let restored_live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read restored A live");
    assert_eq!(restored_live, stable_live);
}

#[cfg(feature = "test-hooks")]
#[test]
fn ordinary_claude_provider_update_rolls_back_profile_reference_and_live_on_failure() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");
    let profile_a = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile A");
    let profile_b = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create profile B");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_a.id,
        "A",
        r#"{ "transactionValue": "A" }"#,
    )
    .expect("save A");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &profile_b.id,
        "B",
        r#"{ "transactionValue": "B" }"#,
    )
    .expect("save B");
    let mut provider = Provider::with_id(
        "ordinary-update-rollback-provider".to_string(),
        "Stable Provider".to_string(),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "synthetic-ordinary-rollback-token",
                "ANTHROPIC_BASE_URL": "https://ordinary-rollback.invalid"
            },
            "stableBase": true
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_profile_id: Some(profile_a.id.clone()),
        ..ProviderMeta::default()
    });
    ProviderService::add(&state, AppType::Claude, provider, true)
        .expect("add current provider with A");
    let stable_live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read stable live");

    let mut edited = ProviderService::list(&state, AppType::Claude)
        .expect("load provider base")
        .swap_remove("ordinary-update-rollback-provider")
        .expect("provider exists");
    edited.name = "Draft Provider".to_string();
    edited.settings_config["draftBase"] = json!(true);
    edited
        .meta
        .as_mut()
        .expect("provider meta")
        .common_config_profile_id = Some(profile_b.id.clone());

    configure_common_config_transaction_faults_for_test(&[
        CommonConfigTransactionFault::AfterLiveWrite,
    ]);
    let result = ProviderService::update(&state, AppType::Claude, None, edited);
    configure_common_config_transaction_faults_for_test(&[]);
    result.expect_err("injected ordinary-update transaction failure must surface");

    let stored = ProviderService::list(&state, AppType::Claude)
        .expect("reload provider")
        .swap_remove("ordinary-update-rollback-provider")
        .expect("provider remains");
    assert_eq!(stored.name, "Stable Provider");
    assert_eq!(stored.settings_config["stableBase"], true);
    assert!(stored.settings_config.get("draftBase").is_none());
    assert_eq!(
        stored
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some(profile_a.id.as_str())
    );
    let restored_live: serde_json::Value =
        read_json_file(&get_claude_settings_path()).expect("read restored live");
    assert_eq!(restored_live, stable_live);
}

#[test]
fn migrate_legacy_common_config_usage_marks_historical_provider_enabled() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Claude)
            .expect("claude manager");
        manager.current = "legacy-provider".to_string();
        manager.providers.insert(
            "legacy-provider".to_string(),
            Provider::with_id(
                "legacy-provider".to_string(),
                "Legacy".to_string(),
                json!({
                    "includeCoAuthoredBy": false,
                    "env": {
                        "ANTHROPIC_API_KEY": "legacy-key"
                    }
                }),
                None,
            ),
        );
    }

    let state = create_test_state_with_config(&config).expect("create test state");
    state
        .db
        .set_config_snippet(
            AppType::Claude.as_str(),
            Some(r#"{ "includeCoAuthoredBy": false }"#.to_string()),
        )
        .expect("set common config snippet");

    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("migrate legacy common config");

    let providers = state
        .db
        .get_all_providers(AppType::Claude.as_str())
        .expect("get providers after migration");
    let provider = providers
        .get("legacy-provider")
        .expect("legacy provider exists");

    assert_eq!(
        provider
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_enabled),
        Some(true),
        "historical provider should be explicitly marked as using common config"
    );
    assert!(
        provider
            .settings_config
            .get("includeCoAuthoredBy")
            .is_none(),
        "common config fields should be stripped from provider storage after migration"
    );
    assert_eq!(
        provider
            .settings_config
            .get("env")
            .and_then(|v| v.get("ANTHROPIC_API_KEY"))
            .and_then(|v| v.as_str()),
        Some("legacy-key"),
        "provider-specific auth should remain untouched"
    );
}

#[test]
fn migrate_legacy_missing_enablement_stays_detached_without_structural_evidence() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    let provider = Provider::with_id(
        "legacy-codex-unknown".to_string(),
        "Legacy Codex unknown".to_string(),
        json!({
            "auth": {"OPENAI_API_KEY": "synthetic-unknown-key"},
            "config": "base_only = true\n"
        }),
        None,
    );
    manager.current = provider.id.clone();
    manager.providers.insert(provider.id.clone(), provider);
    config.common_config_snippets.codex = Some("shared_flag = true\n".to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Codex)
        .expect("migrate Codex legacy slot");

    let provider = ProviderService::list(&state, AppType::Codex)
        .expect("list Codex providers")
        .swap_remove("legacy-codex-unknown")
        .expect("migrated provider");
    assert_eq!(
        provider
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_enabled),
        Some(false)
    );
    assert_eq!(
        provider
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        None
    );
    let provider_toml = provider.settings_config["config"]
        .as_str()
        .expect("provider config string")
        .parse::<toml::Value>()
        .expect("parse provider config");
    assert_eq!(provider_toml["base_only"].as_bool(), Some(true));
    assert!(provider_toml.get("shared_flag").is_none());
}

#[test]
fn migrate_legacy_codex_and_gemini_slots_into_default_profiles_without_leaking_orphans() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Codex)
            .expect("codex manager");
        let mut enabled = Provider::with_id(
            "legacy-codex-enabled".to_string(),
            "Legacy Codex enabled".to_string(),
            json!({
                "auth": {"OPENAI_API_KEY": "codex-key"},
                "config": "model = \"shared-model\"\nshared_flag = true\n"
            }),
            None,
        );
        enabled.meta = Some(ProviderMeta {
            common_config_enabled: Some(true),
            ..ProviderMeta::default()
        });
        let mut disabled = Provider::with_id(
            "legacy-codex-disabled".to_string(),
            "Legacy Codex disabled".to_string(),
            json!({
                "auth": {"OPENAI_API_KEY": "codex-disabled-key"},
                "config": "model = \"shared-model\"\nshared_flag = true\n"
            }),
            None,
        );
        disabled.meta = Some(ProviderMeta {
            common_config_enabled: Some(false),
            ..ProviderMeta::default()
        });
        manager.providers.insert(enabled.id.clone(), enabled);
        manager.providers.insert(disabled.id.clone(), disabled);
        manager.current = "legacy-codex-enabled".to_string();
    }
    {
        let manager = config
            .get_manager_mut(&AppType::Gemini)
            .expect("gemini manager");
        let mut enabled = Provider::with_id(
            "legacy-gemini-enabled".to_string(),
            "Legacy Gemini enabled".to_string(),
            json!({
                "env": {
                    "GEMINI_API_KEY": "gemini-key",
                    "GEMINI_MODEL": "shared-gemini",
                    "SHARED_FLAG": "1"
                },
                "config": {}
            }),
            None,
        );
        enabled.meta = Some(ProviderMeta {
            common_config_enabled: Some(true),
            ..ProviderMeta::default()
        });
        manager.providers.insert(enabled.id.clone(), enabled);
        manager.current = "legacy-gemini-enabled".to_string();
    }
    config.common_config_snippets.codex = Some(
        "model = \"shared-model\"\nshared_flag = true\norphan_api_key = \"orphan-secret\"\n"
            .to_string(),
    );
    config.common_config_snippets.gemini = Some(
        r#"{"GEMINI_MODEL":"shared-gemini","SHARED_FLAG":"1","ORPHAN_API_KEY":"orphan-secret"}"#
            .to_string(),
    );

    let state = create_test_state_with_config(&config).expect("migrate legacy config");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Codex)
        .expect("migrate Codex legacy slot");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Gemini)
        .expect("migrate Gemini legacy slot");

    let codex_default = ProviderService::list_common_config_profiles(&state, AppType::Codex)
        .expect("list Codex profiles")
        .into_iter()
        .find(|profile| profile.id == "codex-default")
        .expect("Codex default profile");
    assert!(codex_default.content.contains("shared_flag = true"));
    assert!(!codex_default.content.contains("orphan_api_key"));

    let codex_providers = ProviderService::list(&state, AppType::Codex).expect("list Codex");
    let enabled = codex_providers
        .get("legacy-codex-enabled")
        .expect("enabled Codex provider");
    assert_eq!(
        enabled
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some("codex-default")
    );
    let enabled_codex_config = enabled.settings_config["config"]
        .as_str()
        .unwrap_or_default();
    assert!(!enabled_codex_config.contains("shared_flag"));
    assert!(enabled_codex_config.contains("orphan_api_key = \"orphan-secret\""));
    let disabled = codex_providers
        .get("legacy-codex-disabled")
        .expect("disabled Codex provider");
    assert_eq!(
        disabled
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        None
    );
    assert!(disabled.settings_config["config"]
        .as_str()
        .unwrap_or_default()
        .contains("shared_flag"));
    let codex_report = state
        .db
        .get_setting("common_config_migration_report_codex")
        .expect("read Codex migration report")
        .expect("Codex report exists");
    assert!(!codex_report.contains("orphan_api_key"));
    assert!(!codex_report.contains("orphan-secret"));

    let gemini_default = ProviderService::list_common_config_profiles(&state, AppType::Gemini)
        .expect("list Gemini profiles")
        .into_iter()
        .find(|profile| profile.id == "gemini-default")
        .expect("Gemini default profile");
    let gemini_content: serde_json::Value =
        serde_json::from_str(&gemini_default.content).expect("valid Gemini profile");
    assert_eq!(gemini_content["SHARED_FLAG"], "1");
    assert!(gemini_content.get("ORPHAN_API_KEY").is_none());
    let gemini_provider = ProviderService::list(&state, AppType::Gemini)
        .expect("list Gemini")
        .swap_remove("legacy-gemini-enabled")
        .expect("enabled Gemini provider");
    assert_eq!(
        gemini_provider
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some("gemini-default")
    );
    assert!(gemini_provider.settings_config["env"]
        .get("SHARED_FLAG")
        .is_none());
    assert_eq!(
        gemini_provider.settings_config["env"]
            .get("ORPHAN_API_KEY")
            .and_then(|value| value.as_str()),
        Some("orphan-secret")
    );
}

#[test]
fn migrate_legacy_codex_array_with_forbidden_field_materializes_the_whole_array() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    let mut enabled = Provider::with_id(
        "legacy-codex-array".to_string(),
        "Legacy Codex array".to_string(),
        json!({
            "auth": {"OPENAI_API_KEY": "synthetic-provider-key"},
            "config": "base_only = true\n"
        }),
        None,
    );
    enabled.meta = Some(ProviderMeta {
        common_config_enabled: Some(true),
        ..ProviderMeta::default()
    });
    manager.current = enabled.id.clone();
    manager.providers.insert(enabled.id.clone(), enabled);
    config.common_config_snippets.codex = Some(
        r#"shared_flag = true
routes = [
  { name = "primary", api_key = "synthetic-array-secret", retries = 2 },
  { name = "fallback", retries = 3 }
]
"#
        .to_string(),
    );

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Codex)
        .expect("migrate Codex legacy array");

    let profile = ProviderService::list_common_config_profiles(&state, AppType::Codex)
        .expect("list Codex profiles")
        .into_iter()
        .find(|profile| profile.id == "codex-default")
        .expect("Codex default profile");
    let profile_toml = profile
        .content
        .parse::<toml::Value>()
        .expect("parse migrated profile");
    assert_eq!(profile_toml["shared_flag"].as_bool(), Some(true));
    assert!(profile_toml.get("routes").is_none());

    let provider = ProviderService::list(&state, AppType::Codex)
        .expect("list Codex providers")
        .swap_remove("legacy-codex-array")
        .expect("migrated provider");
    let provider_toml = provider.settings_config["config"]
        .as_str()
        .expect("provider config string")
        .parse::<toml::Value>()
        .expect("parse provider config");
    assert_eq!(provider_toml["base_only"].as_bool(), Some(true));
    assert!(provider_toml.get("shared_flag").is_none());
    let routes = provider_toml["routes"].as_array().expect("routes array");
    assert_eq!(routes.len(), 2);
    assert_eq!(routes[0]["name"].as_str(), Some("primary"));
    assert_eq!(
        routes[0]["api_key"].as_str(),
        Some("synthetic-array-secret")
    );
    assert_eq!(routes[0]["retries"].as_integer(), Some(2));
    assert_eq!(routes[1]["name"].as_str(), Some("fallback"));
    assert_eq!(routes[1]["retries"].as_integer(), Some(3));
}

#[test]
fn migrate_legacy_forbidden_fields_reports_paths_when_no_provider_owns_them() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    let mut disabled = Provider::with_id(
        "legacy-codex-disabled-only".to_string(),
        "Legacy Codex disabled".to_string(),
        json!({
            "auth": {"OPENAI_API_KEY": "existing-key"},
            "config": "shared_flag = true\n"
        }),
        None,
    );
    disabled.meta = Some(ProviderMeta {
        common_config_enabled: Some(false),
        ..ProviderMeta::default()
    });
    manager.providers.insert(disabled.id.clone(), disabled);
    config.common_config_snippets.codex =
        Some("shared_flag = true\nunowned_api_key = \"unowned-secret\"\n".to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Codex)
        .expect("migrate Codex legacy slot");

    let provider = ProviderService::list(&state, AppType::Codex)
        .expect("list Codex")
        .swap_remove("legacy-codex-disabled-only")
        .expect("disabled provider remains");
    assert!(!provider.settings_config["config"]
        .as_str()
        .unwrap_or_default()
        .contains("unowned-secret"));
    let profile = ProviderService::list_common_config_profiles(&state, AppType::Codex)
        .expect("list Codex profiles")
        .into_iter()
        .find(|profile| profile.id == "codex-default")
        .expect("Codex default profile");
    assert!(!profile.content.contains("unowned_api_key"));
    let report = state
        .db
        .get_setting("common_config_migration_report_codex")
        .expect("read Codex migration report")
        .expect("Codex report exists");
    assert!(report.contains("unowned_api_key"));
    assert!(!report.contains("unowned-secret"));
}

#[test]
fn provider_service_switch_codex_updates_live_and_config() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let legacy_auth = json!({ "OPENAI_API_KEY": "legacy-key" });
    let legacy_config = r#"[mcp_servers.legacy]
type = "stdio"
command = "echo"
"#;
    write_codex_live_atomic(&legacy_auth, Some(legacy_config))
        .expect("seed existing codex live config");

    let mut initial_config = MultiAppConfig::default();
    {
        let manager = initial_config
            .get_manager_mut(&AppType::Codex)
            .expect("codex manager");
        manager.current = "old-provider".to_string();
        manager.providers.insert(
            "old-provider".to_string(),
            Provider::with_id(
                "old-provider".to_string(),
                "Legacy".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "stale"},
                    "config": "stale-config"
                }),
                None,
            ),
        );
        manager.providers.insert(
            "new-provider".to_string(),
            Provider::with_id(
                "new-provider".to_string(),
                "Latest".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "fresh-key"},
                    "config": r#"[mcp_servers.latest]
type = "stdio"
command = "say"
"#
                }),
                None,
            ),
        );
    }

    // 使用新的统一 MCP 结构（v3.7.0+）
    let servers = initial_config
        .mcp
        .servers
        .get_or_insert_with(Default::default);
    servers.insert(
        "echo-server".into(),
        McpServer {
            id: "echo-server".into(),
            name: "Echo Server".into(),
            server: json!({
                "type": "stdio",
                "command": "echo"
            }),
            apps: McpApps {
                claude: false,
                codex: true,
                gemini: false,
                opencode: false,
                hermes: false,
            },
            description: None,
            homepage: None,
            docs: None,
            tags: Vec::new(),
        },
    );

    let state = create_test_state_with_config(&initial_config).expect("create test state");

    ProviderService::switch(&state, AppType::Codex, "new-provider")
        .expect("switch provider should succeed");

    let auth_value: serde_json::Value =
        read_json_file(&k_switch_lib::get_codex_auth_path()).expect("read auth.json");
    assert_eq!(
        auth_value.get("OPENAI_API_KEY").and_then(|v| v.as_str()),
        Some("fresh-key"),
        "live auth.json should reflect new provider"
    );

    let config_text =
        std::fs::read_to_string(k_switch_lib::get_codex_config_path()).expect("read config.toml");
    assert!(
        config_text.contains("mcp_servers.echo-server"),
        "config.toml should contain synced MCP servers"
    );

    let current_id = state
        .db
        .get_current_provider(AppType::Codex.as_str())
        .expect("read current provider after switch");
    assert_eq!(
        current_id.as_deref(),
        Some("new-provider"),
        "current provider updated"
    );

    let providers = state
        .db
        .get_all_providers(AppType::Codex.as_str())
        .expect("read providers after switch");

    let new_provider = providers.get("new-provider").expect("new provider exists");
    let new_config_text = new_provider
        .settings_config
        .get("config")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    // provider 存储的是原始配置，不包含 MCP 同步后的内容
    assert!(
        new_config_text.contains("mcp_servers.latest"),
        "provider config should contain original MCP servers"
    );
    // live 文件额外包含同步的 MCP 服务器
    assert!(
        config_text.contains("mcp_servers.echo-server"),
        "live config should include synced MCP servers"
    );

    let legacy = providers
        .get("old-provider")
        .expect("legacy provider still exists");
    let legacy_auth_value = legacy
        .settings_config
        .get("auth")
        .and_then(|v| v.get("OPENAI_API_KEY"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    assert_eq!(
        legacy_auth_value, "legacy-key",
        "previous provider should be backfilled with live auth"
    );
}

#[cfg(feature = "test-hooks")]
#[test]
fn provider_service_switch_codex_second_write_failure_restores_pair_and_current_state() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let old_auth = json!({ "OPENAI_API_KEY": "sentinel-old-key" });
    let old_config = r#"model = "sentinel-old-model"

[mcp_servers.old]
command = "old-command"
"#;
    write_codex_live_atomic(&old_auth, Some(old_config)).expect("seed old live pair");

    let mut initial_config = MultiAppConfig::default();
    let manager = initial_config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    manager.current = "old-provider".to_string();
    manager.providers.insert(
        "old-provider".to_string(),
        Provider::with_id(
            "old-provider".to_string(),
            "Old provider".to_string(),
            json!({
                "auth": old_auth,
                "config": old_config,
            }),
            None,
        ),
    );
    manager.providers.insert(
        "new-provider".to_string(),
        Provider::with_id(
            "new-provider".to_string(),
            "New provider".to_string(),
            json!({
                "auth": { "OPENAI_API_KEY": "sentinel-new-key" },
                "config": "model = \"sentinel-new-model\"\n",
            }),
            None,
        ),
    );

    let state = create_test_state_with_config(&initial_config).expect("create test state");
    configure_codex_atomic_write_faults_for_test(&[CodexAtomicWriteFault::ConfigWrite]);

    let error = ProviderService::switch(&state, AppType::Codex, "new-provider")
        .expect_err("injected config write failure should abort switch");
    let error_text = error.to_string();
    assert!(!error_text.contains("sentinel-old-key"));
    assert!(!error_text.contains("sentinel-new-key"));

    let live_auth: serde_json::Value = read_json_file(&k_switch_lib::get_codex_auth_path())
        .expect("old auth.json should remain readable");
    let live_config = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("old config.toml should remain readable");
    assert_eq!(live_auth, json!({ "OPENAI_API_KEY": "sentinel-old-key" }));
    assert_eq!(live_config, old_config);

    assert_eq!(
        state
            .db
            .get_current_provider(AppType::Codex.as_str())
            .expect("read database current provider")
            .as_deref(),
        Some("old-provider")
    );
    assert_eq!(
        ProviderService::current(&state, AppType::Codex).expect("read effective current provider"),
        "old-provider"
    );
}

#[cfg(feature = "test-hooks")]
#[test]
fn provider_service_switch_codex_first_write_failure_keeps_pair_and_current_state() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let old_auth = json!({ "OPENAI_API_KEY": "sentinel-old-key" });
    let old_config = "model = \"sentinel-old-model\"\n";
    write_codex_live_atomic(&old_auth, Some(old_config)).expect("seed old live pair");

    let mut initial_config = MultiAppConfig::default();
    let manager = initial_config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    manager.current = "old-provider".to_string();
    manager.providers.insert(
        "old-provider".to_string(),
        Provider::with_id(
            "old-provider".to_string(),
            "Old provider".to_string(),
            json!({ "auth": old_auth, "config": old_config }),
            None,
        ),
    );
    manager.providers.insert(
        "new-provider".to_string(),
        Provider::with_id(
            "new-provider".to_string(),
            "New provider".to_string(),
            json!({
                "auth": { "OPENAI_API_KEY": "sentinel-new-key" },
                "config": "model = \"sentinel-new-model\"\n",
            }),
            None,
        ),
    );

    let state = create_test_state_with_config(&initial_config).expect("create test state");
    configure_codex_atomic_write_faults_for_test(&[CodexAtomicWriteFault::AuthWrite]);

    let error = ProviderService::switch(&state, AppType::Codex, "new-provider")
        .expect_err("injected auth write failure should abort switch");
    let error_text = error.to_string();
    assert!(!error_text.contains("sentinel-old-key"));
    assert!(!error_text.contains("sentinel-new-key"));

    let live_auth: serde_json::Value = read_json_file(&k_switch_lib::get_codex_auth_path())
        .expect("old auth.json should remain readable");
    let live_config = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("old config.toml should remain readable");
    assert_eq!(live_auth, json!({ "OPENAI_API_KEY": "sentinel-old-key" }));
    assert_eq!(live_config, old_config);
    assert_eq!(
        ProviderService::current(&state, AppType::Codex).expect("read effective current provider"),
        "old-provider"
    );
}

#[cfg(feature = "test-hooks")]
#[test]
fn provider_service_switch_codex_reports_rollback_failure_without_credentials() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let old_auth = json!({ "OPENAI_API_KEY": "sentinel-old-key" });
    let old_config = "model = \"sentinel-old-model\"\n";
    write_codex_live_atomic(&old_auth, Some(old_config)).expect("seed old live pair");

    let mut initial_config = MultiAppConfig::default();
    let manager = initial_config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    manager.current = "old-provider".to_string();
    manager.providers.insert(
        "old-provider".to_string(),
        Provider::with_id(
            "old-provider".to_string(),
            "Old provider".to_string(),
            json!({ "auth": old_auth, "config": old_config }),
            None,
        ),
    );
    manager.providers.insert(
        "new-provider".to_string(),
        Provider::with_id(
            "new-provider".to_string(),
            "New provider".to_string(),
            json!({
                "auth": { "OPENAI_API_KEY": "sentinel-new-key" },
                "config": "model = \"sentinel-new-model\"\n",
            }),
            None,
        ),
    );

    let state = create_test_state_with_config(&initial_config).expect("create test state");
    configure_codex_atomic_write_faults_for_test(&[
        CodexAtomicWriteFault::ConfigWrite,
        CodexAtomicWriteFault::AuthRollback,
    ]);

    let error = ProviderService::switch(&state, AppType::Codex, "new-provider")
        .expect_err("rollback failure should be surfaced");
    let error_text = error.to_string();
    assert!(error_text.to_ascii_lowercase().contains("rollback"));
    assert!(error_text.contains("auth.json"));
    assert!(!error_text.contains("sentinel-old-key"));
    assert!(!error_text.contains("sentinel-new-key"));

    let live_config = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("untouched config.toml should remain readable");
    assert_eq!(live_config, old_config);
    assert_eq!(
        ProviderService::current(&state, AppType::Codex).expect("read effective current provider"),
        "old-provider"
    );
}

#[test]
fn provider_service_switch_codex_preserves_live_model_provider_id_for_history() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let legacy_auth = json!({ "OPENAI_API_KEY": "rightcode-key" });
    let legacy_config = r#"model_provider = "rightcode"
model = "gpt-5.4"

[model_providers.rightcode]
name = "RightCode"
base_url = "https://rightcode.example/v1"
wire_api = "responses"
requires_openai_auth = true
"#;
    write_codex_live_atomic(&legacy_auth, Some(legacy_config))
        .expect("seed existing codex live config");

    let mut initial_config = MultiAppConfig::default();
    {
        let manager = initial_config
            .get_manager_mut(&AppType::Codex)
            .expect("codex manager");
        manager.current = "old-provider".to_string();
        manager.providers.insert(
            "old-provider".to_string(),
            Provider::with_id(
                "old-provider".to_string(),
                "RightCode".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "stale"},
                    "config": legacy_config
                }),
                None,
            ),
        );
        manager.providers.insert(
            "new-provider".to_string(),
            Provider::with_id(
                "new-provider".to_string(),
                "AiHubMix".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "fresh-key"},
                    "config": r#"model_provider = "aihubmix"
model = "gpt-5.4"

[model_providers.aihubmix]
name = "AiHubMix"
base_url = "https://aihubmix.example/v1"
wire_api = "responses"
requires_openai_auth = true
"#
                }),
                None,
            ),
        );
    }

    let state = create_test_state_with_config(&initial_config).expect("create test state");

    ProviderService::switch(&state, AppType::Codex, "new-provider")
        .expect("switch provider should succeed");

    let config_text =
        std::fs::read_to_string(k_switch_lib::get_codex_config_path()).expect("read config.toml");
    let parsed: toml::Value = toml::from_str(&config_text).expect("parse config.toml");

    assert_eq!(
        parsed.get("model_provider").and_then(|v| v.as_str()),
        Some("rightcode"),
        "live Codex model_provider should stay stable so resume history remains visible"
    );

    let model_providers = parsed
        .get("model_providers")
        .and_then(|v| v.as_table())
        .expect("model_providers table exists");
    assert!(
        model_providers.get("aihubmix").is_none(),
        "target provider-specific id should be rewritten in live config"
    );
    assert_eq!(
        model_providers
            .get("rightcode")
            .and_then(|v| v.get("base_url"))
            .and_then(|v| v.as_str()),
        Some("https://aihubmix.example/v1"),
        "stable provider id should point at the newly selected supplier endpoint"
    );

    let providers = state
        .db
        .get_all_providers(AppType::Codex.as_str())
        .expect("read providers after switch");
    let new_config_text = providers
        .get("new-provider")
        .expect("new provider exists")
        .settings_config
        .get("config")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert!(
        new_config_text.contains("[model_providers.aihubmix]"),
        "stored provider template should remain provider-specific"
    );
}

#[test]
fn provider_service_switch_codex_backfill_keeps_provider_specific_model_provider_id() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let legacy_auth = json!({ "OPENAI_API_KEY": "rightcode-key" });
    let provider_a_config = r#"model_provider = "rightcode"
model = "gpt-5.4"

[model_providers.rightcode]
name = "RightCode"
base_url = "https://rightcode.example/v1"
wire_api = "responses"
requires_openai_auth = true
"#;
    write_codex_live_atomic(&legacy_auth, Some(provider_a_config))
        .expect("seed existing codex live config");

    let mut initial_config = MultiAppConfig::default();
    {
        let manager = initial_config
            .get_manager_mut(&AppType::Codex)
            .expect("codex manager");
        manager.current = "provider-a".to_string();
        manager.providers.insert(
            "provider-a".to_string(),
            Provider::with_id(
                "provider-a".to_string(),
                "RightCode".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "rightcode-key"},
                    "config": provider_a_config
                }),
                None,
            ),
        );
        manager.providers.insert(
            "provider-b".to_string(),
            Provider::with_id(
                "provider-b".to_string(),
                "AiHubMix".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "aihubmix-key"},
                    "config": r#"model_provider = "aihubmix"
model = "gpt-5.4"
profile = "work"

[model_providers.aihubmix]
name = "AiHubMix"
base_url = "https://aihubmix.example/v1"
wire_api = "responses"
requires_openai_auth = true

[profiles.work]
model_provider = "aihubmix"
model = "gpt-5.4"
"#
                }),
                None,
            ),
        );
        manager.providers.insert(
            "provider-c".to_string(),
            Provider::with_id(
                "provider-c".to_string(),
                "Vendor C".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "vendor-c-key"},
                    "config": r#"model_provider = "vendor_c"
model = "gpt-5.4"

[model_providers.vendor_c]
name = "Vendor C"
base_url = "https://vendor-c.example/v1"
wire_api = "responses"
requires_openai_auth = true
"#
                }),
                None,
            ),
        );
    }

    let state = create_test_state_with_config(&initial_config).expect("create test state");

    ProviderService::switch(&state, AppType::Codex, "provider-b")
        .expect("switch to provider b should succeed");
    ProviderService::switch(&state, AppType::Codex, "provider-c")
        .expect("switch to provider c should succeed");

    let providers = state
        .db
        .get_all_providers(AppType::Codex.as_str())
        .expect("read providers after switches");
    let provider_b_config = providers
        .get("provider-b")
        .expect("provider b exists")
        .settings_config
        .get("config")
        .and_then(|v| v.as_str())
        .expect("provider b config");
    let parsed: toml::Value = toml::from_str(provider_b_config).expect("parse provider b config");

    assert_eq!(
        parsed.get("model_provider").and_then(|v| v.as_str()),
        Some("aihubmix"),
        "backfill should restore provider b's storage-specific model_provider id"
    );
    assert!(
        parsed
            .get("model_providers")
            .and_then(|v| v.get("aihubmix"))
            .is_some(),
        "provider b should keep its own model_providers table after backfill"
    );
    assert_eq!(
        parsed
            .get("profiles")
            .and_then(|v| v.get("work"))
            .and_then(|v| v.get("model_provider"))
            .and_then(|v| v.as_str()),
        Some("aihubmix"),
        "profile overrides should be restored to provider b's storage-specific id"
    );
}

#[test]
fn sync_current_provider_for_app_keeps_live_takeover_and_updates_restore_backup() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Claude)
            .expect("claude manager");
        manager.current = "current-provider".to_string();

        let mut provider = Provider::with_id(
            "current-provider".to_string(),
            "Current".to_string(),
            json!({
                "env": {
                    "ANTHROPIC_AUTH_TOKEN": "real-token",
                    "ANTHROPIC_BASE_URL": "https://claude.example"
                }
            }),
            None,
        );
        provider.meta = Some(ProviderMeta {
            common_config_enabled: Some(true),
            ..Default::default()
        });

        manager
            .providers
            .insert("current-provider".to_string(), provider);
    }

    let state = create_test_state_with_config(&config).expect("create test state");
    state
        .db
        .set_config_snippet(
            AppType::Claude.as_str(),
            Some(r#"{ "includeCoAuthoredBy": false }"#.to_string()),
        )
        .expect("set common config snippet");

    let taken_over_live = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "http://127.0.0.1:15731",
            "ANTHROPIC_AUTH_TOKEN": "CC_SWITCH_LITE_PROXY_MANAGED"
        }
    });
    let settings_path = get_claude_settings_path();
    std::fs::create_dir_all(settings_path.parent().expect("settings dir")).expect("create dir");
    std::fs::write(
        &settings_path,
        serde_json::to_string_pretty(&taken_over_live).expect("serialize taken over live"),
    )
    .expect("write taken over live");

    futures::executor::block_on(state.db.save_live_backup("claude", "{\"env\":{}}"))
        .expect("seed live backup");

    let mut proxy_config = futures::executor::block_on(state.db.get_proxy_config_for_app("claude"))
        .expect("get proxy config");
    proxy_config.enabled = true;
    futures::executor::block_on(state.db.update_proxy_config_for_app(proxy_config))
        .expect("enable takeover");

    ProviderService::sync_current_provider_for_app(&state, AppType::Claude)
        .expect("sync current provider should succeed");

    let live_after: serde_json::Value =
        read_json_file(&settings_path).expect("read live settings after sync");
    assert_eq!(
        live_after, taken_over_live,
        "sync should not overwrite live config while takeover is active"
    );

    let backup = futures::executor::block_on(state.db.get_live_backup("claude"))
        .expect("get live backup")
        .expect("backup exists");
    let backup_value: serde_json::Value =
        serde_json::from_str(&backup.original_config).expect("parse backup value");

    assert_eq!(
        backup_value
            .get("includeCoAuthoredBy")
            .and_then(|v| v.as_bool()),
        Some(false),
        "restore backup should receive the updated effective config"
    );
    assert_eq!(
        backup_value
            .get("env")
            .and_then(|v| v.get("ANTHROPIC_AUTH_TOKEN"))
            .and_then(|v| v.as_str()),
        Some("real-token"),
        "restore backup should preserve the provider token rather than proxy placeholder"
    );
}

#[test]
fn explicitly_cleared_common_snippet_is_not_auto_extracted() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    state
        .db
        .set_config_snippet_cleared(AppType::Claude.as_str(), true)
        .expect("mark snippet explicitly cleared");

    assert!(
        !state
            .db
            .should_auto_extract_config_snippet(AppType::Claude.as_str())
            .expect("check auto-extract eligibility"),
        "explicitly cleared snippets should block auto-extraction"
    );

    state
        .db
        .set_config_snippet(AppType::Claude.as_str(), Some("{}".to_string()))
        .expect("set snippet");
    state
        .db
        .set_config_snippet_cleared(AppType::Claude.as_str(), false)
        .expect("clear explicit-empty marker");

    assert!(
        !state
            .db
            .should_auto_extract_config_snippet(AppType::Claude.as_str())
            .expect("check auto-extract after snippet saved"),
        "existing snippets should also block auto-extraction"
    );
}

#[test]
fn legacy_common_config_migration_flag_roundtrip() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");

    assert!(
        !state
            .db
            .is_legacy_common_config_migrated()
            .expect("initial migration flag"),
        "migration flag should default to false"
    );

    state
        .db
        .set_legacy_common_config_migrated(true)
        .expect("set migration flag");
    assert!(
        state
            .db
            .is_legacy_common_config_migrated()
            .expect("read migration flag"),
        "migration flag should persist once set"
    );

    state
        .db
        .set_legacy_common_config_migrated(false)
        .expect("clear migration flag");
    assert!(
        !state
            .db
            .is_legacy_common_config_migrated()
            .expect("read migration flag after clear"),
        "migration flag should be removable for tests/debugging"
    );
}

#[test]
fn switch_packycode_gemini_updates_security_selected_type() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Gemini)
            .expect("gemini manager");
        manager.current = "packy-gemini".to_string();
        manager.providers.insert(
            "packy-gemini".to_string(),
            Provider::with_id(
                "packy-gemini".to_string(),
                "PackyCode".to_string(),
                json!({
                    "env": {
                        "GEMINI_API_KEY": "pk-key",
                        "GOOGLE_GEMINI_BASE_URL": "https://www.packyapi.com"
                    }
                }),
                Some("https://www.packyapi.com".to_string()),
            ),
        );
    }

    let state = create_test_state_with_config(&config).expect("create test state");

    ProviderService::switch(&state, AppType::Gemini, "packy-gemini")
        .expect("switching to PackyCode Gemini should succeed");

    // Gemini security settings are written to ~/.gemini/settings.json, not Lite settings.json
    let settings_path = home.join(".gemini").join("settings.json");
    assert!(
        settings_path.exists(),
        "Gemini settings.json should exist at {}",
        settings_path.display()
    );
    let raw = std::fs::read_to_string(&settings_path).expect("read gemini settings.json");
    let value: serde_json::Value =
        serde_json::from_str(&raw).expect("parse gemini settings.json after switch");

    assert_eq!(
        value
            .pointer("/security/auth/selectedType")
            .and_then(|v| v.as_str()),
        Some("gemini-api-key"),
        "PackyCode Gemini should set security.auth.selectedType"
    );
}

#[test]
fn packycode_partner_meta_triggers_security_flag_even_without_keywords() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Gemini)
            .expect("gemini manager");
        manager.current = "packy-meta".to_string();
        let mut provider = Provider::with_id(
            "packy-meta".to_string(),
            "Generic Gemini".to_string(),
            json!({
                "env": {
                    "GEMINI_API_KEY": "pk-meta",
                    "GOOGLE_GEMINI_BASE_URL": "https://generativelanguage.googleapis.com"
                }
            }),
            Some("https://example.com".to_string()),
        );
        provider.meta = Some(ProviderMeta {
            partner_promotion_key: Some("packycode".to_string()),
            ..ProviderMeta::default()
        });
        manager.providers.insert("packy-meta".to_string(), provider);
    }

    let state = create_test_state_with_config(&config).expect("create test state");

    ProviderService::switch(&state, AppType::Gemini, "packy-meta")
        .expect("switching to partner meta provider should succeed");

    // Gemini security settings are written to ~/.gemini/settings.json, not Lite settings.json
    let settings_path = home.join(".gemini").join("settings.json");
    assert!(
        settings_path.exists(),
        "Gemini settings.json should exist at {}",
        settings_path.display()
    );
    let raw = std::fs::read_to_string(&settings_path).expect("read gemini settings.json");
    let value: serde_json::Value =
        serde_json::from_str(&raw).expect("parse gemini settings.json after switch");

    assert_eq!(
        value
            .pointer("/security/auth/selectedType")
            .and_then(|v| v.as_str()),
        Some("gemini-api-key"),
        "Partner meta should set security.auth.selectedType even without packy keywords"
    );
}

#[test]
fn switch_google_official_gemini_preserves_env_vars() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Gemini)
            .expect("gemini manager");
        manager.current = "google-official".to_string();
        let mut provider = Provider::with_id(
            "google-official".to_string(),
            "Google".to_string(),
            json!({
                "env": {
                    "GEMINI_MODEL": "gemini-2.5-pro"
                }
            }),
            Some("https://ai.google.dev".to_string()),
        );
        provider.meta = Some(ProviderMeta {
            partner_promotion_key: Some("google-official".to_string()),
            ..ProviderMeta::default()
        });
        manager
            .providers
            .insert("google-official".to_string(), provider);
    }

    let state = create_test_state_with_config(&config).expect("create test state");

    ProviderService::switch(&state, AppType::Gemini, "google-official")
        .expect("switching to Google official Gemini should succeed");

    // Verify env vars are preserved in ~/.gemini/.env
    let env_path = home.join(".gemini").join(".env");
    assert!(
        env_path.exists(),
        "Gemini .env should exist at {}",
        env_path.display()
    );
    let env_content = std::fs::read_to_string(&env_path).expect("read gemini .env");
    assert!(
        env_content.contains("GEMINI_MODEL=gemini-2.5-pro"),
        "GEMINI_MODEL should be preserved in .env, got: {env_content}"
    );

    // Verify OAuth security flag is still set correctly
    let gemini_settings = home.join(".gemini").join("settings.json");
    let gemini_raw = std::fs::read_to_string(&gemini_settings).expect("read gemini settings");
    let gemini_value: serde_json::Value =
        serde_json::from_str(&gemini_raw).expect("parse gemini settings");
    assert_eq!(
        gemini_value
            .pointer("/security/auth/selectedType")
            .and_then(|v| v.as_str()),
        Some("oauth-personal"),
        "OAuth security flag should still be set"
    );
}

#[test]
fn provider_service_switch_claude_updates_live_and_state() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let settings_path = get_claude_settings_path();
    if let Some(parent) = settings_path.parent() {
        std::fs::create_dir_all(parent).expect("create claude settings dir");
    }
    let legacy_live = json!({
        "env": {
            "ANTHROPIC_API_KEY": "legacy-key"
        },
        "workspace": {
            "path": "/tmp/workspace"
        }
    });
    std::fs::write(
        &settings_path,
        serde_json::to_string_pretty(&legacy_live).expect("serialize legacy live"),
    )
    .expect("seed claude live config");

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Claude)
            .expect("claude manager");
        manager.current = "old-provider".to_string();
        manager.providers.insert(
            "old-provider".to_string(),
            Provider::with_id(
                "old-provider".to_string(),
                "Legacy Claude".to_string(),
                json!({
                    "env": { "ANTHROPIC_API_KEY": "stale-key" }
                }),
                None,
            ),
        );
        manager.providers.insert(
            "new-provider".to_string(),
            Provider::with_id(
                "new-provider".to_string(),
                "Fresh Claude".to_string(),
                json!({
                    "env": { "ANTHROPIC_API_KEY": "fresh-key" },
                    "workspace": { "path": "/tmp/new-workspace" }
                }),
                None,
            ),
        );
    }

    let state = create_test_state_with_config(&config).expect("create test state");

    ProviderService::switch(&state, AppType::Claude, "new-provider")
        .expect("switch provider should succeed");

    let live_after: serde_json::Value =
        read_json_file(&settings_path).expect("read claude live settings");
    assert_eq!(
        live_after
            .get("env")
            .and_then(|env| env.get("ANTHROPIC_API_KEY"))
            .and_then(|key| key.as_str()),
        Some("fresh-key"),
        "live settings.json should reflect new provider auth"
    );

    let providers = state
        .db
        .get_all_providers(AppType::Claude.as_str())
        .expect("get all providers");
    let current_id = state
        .db
        .get_current_provider(AppType::Claude.as_str())
        .expect("get current provider");
    assert_eq!(
        current_id.as_deref(),
        Some("new-provider"),
        "current provider updated"
    );

    let legacy_provider = providers
        .get("old-provider")
        .expect("legacy provider still exists");
    assert_eq!(
        legacy_provider.settings_config, legacy_live,
        "previous provider should receive backfilled live config"
    );
}

#[test]
fn provider_service_switch_missing_provider_returns_error() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");

    let err = ProviderService::switch(&state, AppType::Claude, "missing")
        .expect_err("switching missing provider should fail");
    match err {
        AppError::Message(msg) => {
            assert!(
                msg.contains("不存在") || msg.contains("not found"),
                "expected provider not found message, got {msg}"
            );
        }
        other => panic!("expected Message error for provider not found, got {other:?}"),
    }
}

#[test]
fn provider_service_switch_codex_missing_auth_returns_error() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Codex)
            .expect("codex manager");
        manager.providers.insert(
            "invalid".to_string(),
            Provider::with_id(
                "invalid".to_string(),
                "Broken Codex".to_string(),
                json!({
                    "config": "[mcp_servers.test]\ncommand = \"noop\""
                }),
                None,
            ),
        );
    }

    let state = create_test_state_with_config(&config).expect("create test state");

    let err = ProviderService::switch(&state, AppType::Codex, "invalid")
        .expect_err("switching should fail without auth");
    match err {
        AppError::Config(msg) => assert!(
            msg.contains("auth"),
            "expected auth related message, got {msg}"
        ),
        other => panic!("expected config error, got {other:?}"),
    }
}

#[test]
fn provider_service_delete_codex_removes_provider_and_files() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Codex)
            .expect("codex manager");
        manager.current = "keep".to_string();
        manager.providers.insert(
            "keep".to_string(),
            Provider::with_id(
                "keep".to_string(),
                "Keep".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "keep-key"},
                    "config": ""
                }),
                None,
            ),
        );
        manager.providers.insert(
            "to-delete".to_string(),
            Provider::with_id(
                "to-delete".to_string(),
                "DeleteCodex".to_string(),
                json!({
                    "auth": {"OPENAI_API_KEY": "delete-key"},
                    "config": ""
                }),
                None,
            ),
        );
    }

    let sanitized = sanitize_provider_name("DeleteCodex");
    let codex_dir = home.join(".codex");
    std::fs::create_dir_all(&codex_dir).expect("create codex dir");
    let auth_path = codex_dir.join(format!("auth-{sanitized}.json"));
    let cfg_path = codex_dir.join(format!("config-{sanitized}.toml"));
    std::fs::write(&auth_path, "{}").expect("seed auth file");
    std::fs::write(&cfg_path, "base_url = \"https://example\"").expect("seed config file");

    let app_state = create_test_state_with_config(&config).expect("create test state");

    ProviderService::delete(&app_state, AppType::Codex, "to-delete")
        .expect("delete provider should succeed");

    let providers = app_state
        .db
        .get_all_providers(AppType::Codex.as_str())
        .expect("get all providers");
    assert!(
        !providers.contains_key("to-delete"),
        "provider entry should be removed"
    );
    // v3.7.0+ 不再使用供应商特定文件（如 auth-*.json, config-*.toml）
    // 删除供应商只影响数据库记录，不清理这些旧格式文件
}

#[test]
fn provider_service_delete_claude_removes_provider_files() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Claude)
            .expect("claude manager");
        manager.current = "keep".to_string();
        manager.providers.insert(
            "keep".to_string(),
            Provider::with_id(
                "keep".to_string(),
                "Keep".to_string(),
                json!({
                    "env": { "ANTHROPIC_API_KEY": "keep-key" }
                }),
                None,
            ),
        );
        manager.providers.insert(
            "delete".to_string(),
            Provider::with_id(
                "delete".to_string(),
                "DeleteClaude".to_string(),
                json!({
                    "env": { "ANTHROPIC_API_KEY": "delete-key" }
                }),
                None,
            ),
        );
    }

    let sanitized = sanitize_provider_name("DeleteClaude");
    let claude_dir = home.join(".claude");
    std::fs::create_dir_all(&claude_dir).expect("create claude dir");
    let by_name = claude_dir.join(format!("settings-{sanitized}.json"));
    let by_id = claude_dir.join("settings-delete.json");
    std::fs::write(&by_name, "{}").expect("seed settings by name");
    std::fs::write(&by_id, "{}").expect("seed settings by id");

    let app_state = create_test_state_with_config(&config).expect("create test state");

    ProviderService::delete(&app_state, AppType::Claude, "delete").expect("delete claude provider");

    let providers = app_state
        .db
        .get_all_providers(AppType::Claude.as_str())
        .expect("get all providers");
    assert!(
        !providers.contains_key("delete"),
        "claude provider should be removed"
    );
    // v3.7.0+ 不再使用供应商特定文件（如 settings-*.json）
    // 删除供应商只影响数据库记录，不清理这些旧格式文件
}

#[test]
fn provider_service_delete_current_provider_returns_error() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    {
        let manager = config
            .get_manager_mut(&AppType::Claude)
            .expect("claude manager");
        manager.current = "keep".to_string();
        manager.providers.insert(
            "keep".to_string(),
            Provider::with_id(
                "keep".to_string(),
                "Keep".to_string(),
                json!({
                    "env": { "ANTHROPIC_API_KEY": "keep-key" }
                }),
                None,
            ),
        );
    }

    let app_state = create_test_state_with_config(&config).expect("create test state");

    let err = ProviderService::delete(&app_state, AppType::Claude, "keep")
        .expect_err("deleting current provider should fail");
    match err {
        AppError::Localized { zh, .. } => assert!(
            zh.contains("不能删除当前正在使用的供应商")
                || zh.contains("无法删除当前正在使用的供应商"),
            "unexpected message: {zh}"
        ),
        AppError::Config(msg) => assert!(
            msg.contains("不能删除当前正在使用的供应商")
                || msg.contains("无法删除当前正在使用的供应商"),
            "unexpected message: {msg}"
        ),
        AppError::Message(msg) => assert!(
            msg.contains("不能删除当前正在使用的供应商")
                || msg.contains("无法删除当前正在使用的供应商"),
            "unexpected message: {msg}"
        ),
        other => panic!("expected Config/Message error, got {other:?}"),
    }
}

#[test]
fn saving_codex_default_profile_with_retry_and_timeout_fields_persists_them_to_disk() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let codex = home.join(".codex");
    std::fs::create_dir_all(&codex).expect("create codex dir");
    std::fs::write(
        codex.join("config.toml"),
        concat!(
            "model_provider = \"custom\"
",
            "model = \"gpt-5.6-sol\"
",
            "
[model_providers.custom]
",
            "base_url = \"https://anyrouter.invalid/v1\"
",
            "wire_api = \"responses\"
",
        ),
    )
    .expect("write seed codex config");
    let state = create_test_state().expect("create test state");

    let default_profile = state
        .db
        .list_common_config_profiles(AppType::Codex.as_str())
        .expect("list Codex profiles")
        .into_iter()
        .find(|profile| profile.is_default)
        .expect("codex default profile exists");
    assert_eq!(default_profile.id, "codex-default");

    // request_max_retries/stream_max_retries/stream_idle_timeout_ms 出现在顶层
    // 是合法的 Codex 配置（上游 ConfigToml 不 deny_unknown_fields），应允许保存。
    let retry_heavy = concat!(
        "model = \"gpt-5.6-sol\"
",
        "request_max_retries = 6
",
        "stream_max_retries = 12
",
        "stream_idle_timeout_ms = 600000
",
        "suppress_unstable_features_warning = true
",
        "
[approval]
",
        "approval_policy = \"never\"
",
    );
    ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &default_profile.id,
        "default",
        retry_heavy,
    )
    .expect("default profile with retry/timeout fields must save");

    let disk = std::fs::read_to_string(k_switch_lib::get_codex_config_path())
        .expect("read codex config after default save");
    for key in [
        "request_max_retries = 6",
        "stream_max_retries = 12",
        "stream_idle_timeout_ms = 600000",
        "suppress_unstable_features_warning = true",
        "approval_policy = \"never\"",
    ] {
        assert!(disk.contains(key), "磁盘应保留 {key}");
    }
    assert!(disk.contains("model_provider = \"custom\""));
    assert!(disk.contains("[model_providers.custom]"));

    // 读回的 default（live 视图）与磁盘一致
    let profiles = k_switch_lib::list_profiles_with_live_default(&state.db, &AppType::Codex)
        .expect("live default after save");
    let live_default = profiles
        .iter()
        .find(|profile| profile.is_default)
        .expect("live default");
    for key in [
        "request_max_retries = 6",
        "stream_max_retries = 12",
        "stream_idle_timeout_ms = 600000",
    ] {
        assert!(
            live_default.content.contains(key),
            "default 面板应与磁盘一致：{key}"
        );
    }
}

#[test]
fn codex_profile_save_rejects_routing_fields_with_actionable_message() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let profile = ProviderService::create_common_config_profile(&state, AppType::Codex)
        .expect("create Codex profile");

    let err = ProviderService::save_common_config_profile(
        &state,
        AppType::Codex,
        &profile.id,
        "seed",
        "base_url = \"https://anyrouter.invalid/v1\"
",
    )
    .expect_err("base_url must remain rejected");
    let message = err.to_string();
    assert!(
        message.contains("路由配置"),
        "error must guide user back to the routing panel: {message}"
    );
}
