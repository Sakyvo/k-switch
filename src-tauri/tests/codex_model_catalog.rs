#[cfg(feature = "test-hooks")]
use k_switch_lib::{configure_codex_atomic_write_faults_for_test, CodexAtomicWriteFault};
use k_switch_lib::{
    switch_provider_test_hook, write_codex_live_atomic, AppType, MultiAppConfig, Provider,
    ProviderMeta,
};
use serde_json::{json, Value};

#[path = "support.rs"]
mod support;
use support::{create_test_state_with_config, ensure_test_home, reset_test_fs, test_mutex};

const LITE_CATALOG_FILENAME: &str = "k-switch-model-catalog.json";

fn mapped_provider(id: &str, display_suffix: &str, actual_suffix: &str) -> Provider {
    Provider::with_id(
        id.to_string(),
        id.to_string(),
        json!({
            "auth": {"OPENAI_API_KEY": "test-key"},
            "config": format!(
                "model_provider = \"{id}\"\nmodel = \"grok-{actual_suffix}\"\n\n[model_providers.{id}]\nbase_url = \"https://example.com/v1\"\nwire_api = \"responses\"\nrequires_openai_auth = true\n"
            ),
            "modelCatalog": {
                "models": [
                    {"displayName": format!("gpt-{display_suffix}"), "model": format!("grok-{actual_suffix}")},
                    {"displayName": "gpt-5.5", "model": "grok-4.3"}
                ]
            }
        }),
        None,
    )
}

fn unmapped_provider(id: &str) -> Provider {
    Provider::with_id(
        id.to_string(),
        id.to_string(),
        json!({
            "auth": {"OPENAI_API_KEY": "test-key"},
            "config": format!(
                "model_provider = \"{id}\"\nmodel = \"gpt-5.6-sol\"\n\n[model_providers.{id}]\nbase_url = \"https://example.com/v1\"\nwire_api = \"responses\"\nrequires_openai_auth = true\n"
            )
        }),
        None,
    )
}

fn seed_foreign_catalog(home: &std::path::Path) -> String {
    let config = r#"model_provider = "foreign"
model = "external-model"
model_catalog_json = "user-model-catalog.json"

[model_providers.foreign]
base_url = "https://foreign.example/v1"
wire_api = "responses"
"#;
    write_codex_live_atomic(&json!({"OPENAI_API_KEY": "original-key"}), Some(config))
        .expect("seed Codex config with a foreign catalog pointer");
    std::fs::write(
        home.join(".codex/user-model-catalog.json"),
        "foreign catalog content",
    )
    .expect("seed foreign catalog file");
    config.to_string()
}

#[test]
fn direct_codex_switch_projects_ordered_provider_mappings_to_lite_catalog() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    manager.providers.insert(
        "mapped".to_string(),
        mapped_provider("mapped", "5.6-sol", "4.5"),
    );
    let state = create_test_state_with_config(&config).expect("create test state");

    switch_provider_test_hook(&state, AppType::Codex, "mapped")
        .expect("direct Codex switch should write the mapped provider");

    let config_text = std::fs::read_to_string(home.join(".codex/config.toml"))
        .expect("read projected config.toml");
    let config_toml: toml::Value = toml::from_str(&config_text).expect("parse config.toml");
    assert_eq!(
        config_toml
            .get("model_catalog_json")
            .and_then(toml::Value::as_str),
        Some(LITE_CATALOG_FILENAME)
    );

    let catalog_text = std::fs::read_to_string(home.join(".codex").join(LITE_CATALOG_FILENAME))
        .expect("read Lite model catalog");
    let catalog: Value = serde_json::from_str(&catalog_text).expect("parse Lite model catalog");
    let models = catalog["models"].as_array().expect("catalog models array");
    assert_eq!(models.len(), 2);
    assert_eq!(models[0]["display_name"], json!("gpt-5.6-sol"));
    assert_eq!(models[0]["slug"], json!("grok-4.5"));
    assert_eq!(models[1]["display_name"], json!("gpt-5.5"));
    assert_eq!(models[1]["slug"], json!("grok-4.3"));
    assert!(models[0]["priority"].as_u64() < models[1]["priority"].as_u64());
}

#[test]
fn codex_mapping_remains_provider_scoped_across_a_b_a_switches() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    manager
        .providers
        .insert("a".to_string(), mapped_provider("a", "a-menu", "a-actual"));
    manager
        .providers
        .insert("b".to_string(), mapped_provider("b", "b-menu", "b-actual"));
    let state = create_test_state_with_config(&config).expect("create test state");

    for provider_id in ["a", "b", "a"] {
        switch_provider_test_hook(&state, AppType::Codex, provider_id)
            .unwrap_or_else(|error| panic!("switch to {provider_id}: {error}"));
    }

    let catalog_text = std::fs::read_to_string(home.join(".codex").join(LITE_CATALOG_FILENAME))
        .expect("A catalog should be restored on the final switch");
    let catalog: Value = serde_json::from_str(&catalog_text).expect("parse final catalog");
    assert_eq!(catalog["models"][0]["display_name"], json!("gpt-a-menu"));
    assert_eq!(catalog["models"][0]["slug"], json!("grok-a-actual"));

    let providers = state
        .db
        .get_all_providers(AppType::Codex.as_str())
        .expect("load stored Codex providers");
    assert!(!providers["a"].settings_config["config"]
        .as_str()
        .unwrap_or_default()
        .contains("model_catalog_json"));
    assert!(!providers["b"].settings_config["config"]
        .as_str()
        .unwrap_or_default()
        .contains("model_catalog_json"));
    assert_eq!(
        providers["b"].settings_config["modelCatalog"]["models"][0]["slug"],
        Value::Null,
        "stored mappings use the simplified provider-private shape"
    );
    assert_eq!(
        providers["b"].settings_config["modelCatalog"]["models"][0]["model"],
        json!("grok-b-actual")
    );
}

#[test]
fn mapped_switch_refuses_to_replace_a_foreign_live_catalog() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let original_config = seed_foreign_catalog(home);
    let lite_catalog_path = home.join(".codex").join(LITE_CATALOG_FILENAME);
    std::fs::write(&lite_catalog_path, "stale Lite catalog").expect("seed stale Lite catalog");

    let mut config = MultiAppConfig::default();
    config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager")
        .providers
        .insert(
            "mapped".to_string(),
            mapped_provider("mapped", "5.6-sol", "4.5"),
        );
    let state = create_test_state_with_config(&config).expect("create test state");

    switch_provider_test_hook(&state, AppType::Codex, "mapped")
        .expect_err("Lite mapping must not replace a foreign live catalog");

    assert_eq!(
        std::fs::read_to_string(home.join(".codex/config.toml"))
            .expect("read preserved config.toml"),
        original_config
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".codex/user-model-catalog.json"))
            .expect("read preserved foreign catalog"),
        "foreign catalog content"
    );
    assert_eq!(
        std::fs::read_to_string(lite_catalog_path).expect("read untouched Lite file"),
        "stale Lite catalog"
    );
}

#[test]
fn empty_mapping_preserves_foreign_pointer_and_removes_only_lite_file() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    seed_foreign_catalog(home);
    let lite_catalog_path = home.join(".codex").join(LITE_CATALOG_FILENAME);
    std::fs::write(&lite_catalog_path, "stale Lite catalog").expect("seed stale Lite catalog");

    let mut config = MultiAppConfig::default();
    config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager")
        .providers
        .insert("plain".to_string(), unmapped_provider("plain"));
    let state = create_test_state_with_config(&config).expect("create test state");

    switch_provider_test_hook(&state, AppType::Codex, "plain")
        .expect("unmapped provider should preserve the foreign pointer");

    let config_text = std::fs::read_to_string(home.join(".codex/config.toml"))
        .expect("read resulting config.toml");
    let config_toml: toml::Value = toml::from_str(&config_text).expect("parse resulting config");
    assert_eq!(
        config_toml
            .get("model_catalog_json")
            .and_then(toml::Value::as_str),
        Some("user-model-catalog.json")
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".codex/user-model-catalog.json"))
            .expect("read preserved foreign catalog"),
        "foreign catalog content"
    );
    assert!(!lite_catalog_path.exists());
}

#[test]
fn switching_to_an_unmapped_provider_removes_only_lite_projection_state() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    manager.providers.insert(
        "mapped".to_string(),
        mapped_provider("mapped", "5.6-sol", "4.5"),
    );
    manager
        .providers
        .insert("plain".to_string(), unmapped_provider("plain"));
    let state = create_test_state_with_config(&config).expect("create test state");

    switch_provider_test_hook(&state, AppType::Codex, "mapped").expect("switch to mapped");
    switch_provider_test_hook(&state, AppType::Codex, "plain").expect("switch to unmapped");

    let config_text =
        std::fs::read_to_string(home.join(".codex/config.toml")).expect("read unmapped config");
    let config_toml: toml::Value = toml::from_str(&config_text).expect("parse unmapped config");
    assert!(config_toml.get("model_catalog_json").is_none());
    assert!(!home.join(".codex").join(LITE_CATALOG_FILENAME).exists());
}

#[test]
fn common_config_can_override_runtime_model_without_owning_menu_mappings() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut provider = mapped_provider("mapped", "5.6-sol", "4.5");
    provider.meta = Some(ProviderMeta {
        common_config_enabled: Some(true),
        ..Default::default()
    });
    let mut config = MultiAppConfig::default();
    config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager")
        .providers
        .insert("mapped".to_string(), provider);
    let state = create_test_state_with_config(&config).expect("create test state");
    state
        .db
        .set_config_snippet("codex", Some("model = \"profile-model\"\n".to_string()))
        .expect("set Codex common config");

    switch_provider_test_hook(&state, AppType::Codex, "mapped")
        .expect("switch with effective common config");

    let live_config =
        std::fs::read_to_string(home.join(".codex/config.toml")).expect("read effective config");
    let live_toml: toml::Value = toml::from_str(&live_config).expect("parse effective config");
    assert_eq!(
        live_toml.get("model").and_then(toml::Value::as_str),
        Some("profile-model")
    );
    let stored = state
        .db
        .get_provider_by_id("mapped", AppType::Codex.as_str())
        .expect("read provider")
        .expect("mapped provider exists");
    assert!(stored.settings_config.get("modelCatalog").is_some());
    assert!(stored.settings_config["config"]
        .as_str()
        .unwrap_or_default()
        .contains("model = \"grok-4.5\""));
}

#[test]
#[cfg(feature = "test-hooks")]
fn catalog_write_failure_rolls_back_the_complete_codex_live_set() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    manager
        .providers
        .insert("a".to_string(), mapped_provider("a", "a-menu", "a-actual"));
    manager
        .providers
        .insert("b".to_string(), mapped_provider("b", "b-menu", "b-actual"));
    let state = create_test_state_with_config(&config).expect("create test state");
    switch_provider_test_hook(&state, AppType::Codex, "a").expect("seed provider A live set");

    let auth_path = home.join(".codex/auth.json");
    let config_path = home.join(".codex/config.toml");
    let catalog_path = home.join(".codex").join(LITE_CATALOG_FILENAME);
    let original_auth = std::fs::read(&auth_path).expect("read original auth");
    let original_config = std::fs::read(&config_path).expect("read original config");
    let original_catalog = std::fs::read(&catalog_path).expect("read original catalog");

    configure_codex_atomic_write_faults_for_test(&[CodexAtomicWriteFault::CatalogWrite]);
    switch_provider_test_hook(&state, AppType::Codex, "b")
        .expect_err("injected catalog failure should abort the switch");

    assert_eq!(
        std::fs::read(auth_path).expect("read rolled back auth"),
        original_auth
    );
    assert_eq!(
        std::fs::read(config_path).expect("read rolled back config"),
        original_config
    );
    assert_eq!(
        std::fs::read(catalog_path).expect("read rolled back catalog"),
        original_catalog
    );
    assert_eq!(
        state
            .db
            .get_current_provider(AppType::Codex.as_str())
            .expect("read current provider")
            .as_deref(),
        Some("a")
    );
}
