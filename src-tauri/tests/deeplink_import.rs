use std::sync::Arc;

use k_switch_lib::{
    import_provider_from_deeplink, parse_deeplink_url, AppState, AppType, Database,
    NewProviderCommonConfigPolicy, ProviderService,
};

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

#[test]
fn deeplink_import_claude_provider_persists_to_db() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let url = "k-switch://v1/import?resource=provider&app=claude&name=DeepLink%20Claude&homepage=https%3A%2F%2Fexample.com&endpoint=https%3A%2F%2Fapi.example.com%2Fv1&apiKey=sk-test-claude-key&model=claude-sonnet-4&icon=claude";
    let request = parse_deeplink_url(url).expect("parse deeplink url");

    let db = Arc::new(Database::memory().expect("create memory db"));
    let state = AppState::new(db.clone());
    let selected = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create selected Claude profile");
    ProviderService::save_new_provider_common_config_policy(
        &state,
        NewProviderCommonConfigPolicy {
            enabled: true,
            claude_profile_id: selected.id.clone(),
            codex_profile_id: "codex-default".to_string(),
            gemini_profile_id: "gemini-default".to_string(),
        },
    )
    .expect("select custom Claude profile for new providers");

    let provider_id = import_provider_from_deeplink(&state, request.clone())
        .expect("import provider from deeplink");

    // Verify DB state
    let providers = db.get_all_providers("claude").expect("get providers");
    let provider = providers
        .get(&provider_id)
        .expect("provider created via deeplink");

    assert_eq!(provider.name, request.name.clone().unwrap());
    assert_eq!(provider.website_url.as_deref(), request.homepage.as_deref());
    let auth_token = provider
        .settings_config
        .pointer("/env/ANTHROPIC_AUTH_TOKEN")
        .and_then(|v| v.as_str());
    let base_url = provider
        .settings_config
        .pointer("/env/ANTHROPIC_BASE_URL")
        .and_then(|v| v.as_str());
    assert_eq!(auth_token, request.api_key.as_deref());
    assert_eq!(base_url, request.endpoint.as_deref());
    assert_eq!(
        provider
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        Some(selected.id.as_str()),
        "deep-link creation should use the current new-provider policy"
    );
}

#[test]
fn deeplink_import_codex_provider_builds_auth_and_config() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let url = "k-switch://v1/import?resource=provider&app=codex&name=DeepLink%20Codex&homepage=https%3A%2F%2Fopenai.example&endpoint=https%3A%2F%2Fapi.openai.example%2Fv1&apiKey=sk-test-codex-key&model=gpt-4o";
    let request = parse_deeplink_url(url).expect("parse deeplink url");

    let db = Arc::new(Database::memory().expect("create memory db"));
    let state = AppState::new(db.clone());
    ProviderService::save_new_provider_common_config_policy(
        &state,
        NewProviderCommonConfigPolicy {
            enabled: false,
            claude_profile_id: "claude-default".to_string(),
            codex_profile_id: "codex-default".to_string(),
            gemini_profile_id: "gemini-default".to_string(),
        },
    )
    .expect("disable new-provider common-config policy");

    let provider_id = import_provider_from_deeplink(&state, request.clone())
        .expect("import provider from deeplink");

    let providers = db.get_all_providers("codex").expect("get providers");
    let provider = providers
        .get(&provider_id)
        .expect("provider created via deeplink");

    assert_eq!(provider.name, request.name.clone().unwrap());
    assert_eq!(provider.website_url.as_deref(), request.homepage.as_deref());
    let auth_value = provider
        .settings_config
        .pointer("/auth/OPENAI_API_KEY")
        .and_then(|v| v.as_str());
    let config_text = provider
        .settings_config
        .get("config")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert_eq!(auth_value, request.api_key.as_deref());
    assert!(
        config_text.contains(request.endpoint.as_deref().unwrap()),
        "config.toml content should contain endpoint"
    );
    assert!(
        config_text.contains("model = \"gpt-4o\""),
        "config.toml content should contain model setting"
    );
    assert_eq!(
        provider
            .meta
            .as_ref()
            .and_then(|meta| meta.common_config_profile_id.as_deref()),
        None,
        "disabled creation policy should leave a deep-link provider detached"
    );
}
