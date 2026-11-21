use std::fs;

use k_switch_lib::{AppType, Provider, ProviderService};
use serde_json::json;

#[path = "support.rs"]
mod support;
use support::{create_test_state, ensure_test_home, reset_test_fs, test_mutex};

fn codex_provider(id: &str, base_url: &str) -> Provider {
    serde_json::from_value(json!({
        "id": id,
        "name": id,
        "settingsConfig": {
            "auth": { "OPENAI_API_KEY": "placeholder" },
            "config": format!(
                "model_provider = \"{id}\"

[model_providers.{id}]
base_url = \"{base_url}\"
"
            ),
        },
    }))
    .expect("build provider")
}

fn write_codex_config(home: &std::path::Path, body: &str) {
    let dir = home.join(".codex");
    fs::create_dir_all(&dir).expect("create codex dir");
    fs::write(dir.join("config.toml"), body).expect("write codex config");
}

fn read_codex_config(home: &std::path::Path) -> String {
    fs::read_to_string(home.join(".codex").join("config.toml")).unwrap_or_default()
}

#[test]
fn saving_a_non_active_provider_does_not_write_the_harness() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    let active = codex_provider("active", "https://active.invalid/v1");
    let idle = codex_provider("idle", "https://idle.invalid/v1");
    ProviderService::add(&state, AppType::Codex, active.clone(), false).expect("add active");
    ProviderService::add(&state, AppType::Codex, idle.clone(), false).expect("add idle");
    ProviderService::switch(&state, AppType::Codex, "active").expect("switch to active");

    let before = read_codex_config(home);
    assert!(before.contains("active.invalid"));

    // 编辑并保存非当前服务商
    let mut edited = idle.clone();
    edited.settings_config = json!({
        "auth": { "OPENAI_API_KEY": "placeholder" },
        "config": "model_provider = \"idle\"\n\n[model_providers.idle]\nbase_url = \"https://edited.invalid/v1\"\n",
    });
    ProviderService::update(&state, AppType::Codex, Some("idle"), edited).expect("update idle");

    let after = read_codex_config(home);
    assert_eq!(before, after);
    assert!(!after.contains("edited.invalid"));
}

#[test]
fn a_switch_composes_from_the_current_disk_rather_than_a_stored_snapshot() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let state = create_test_state().expect("create test state");

    // 数据库里留着一份旧的通用配置片段
    state
        .db
        .set_config_snippet(
            "codex",
            Some(
                "model_reasoning_effort = \"stale\"
"
                .to_string(),
            ),
        )
        .expect("seed stale snippet");

    let mut provider = codex_provider("only", "https://only.invalid/v1");
    provider.meta = Some(
        serde_json::from_value(json!({ "commonConfigEnabled": true }))
            .expect("build provider meta"),
    );
    ProviderService::add(&state, AppType::Codex, provider, false).expect("add provider");
    ProviderService::switch(&state, AppType::Codex, "only").expect("first switch");

    // 磁盘上的通用配置随后被外部改成另一个值（整体重写，避免重复键）
    write_codex_config(
        home,
        concat!(
            "model_reasoning_effort = \"from-disk\"
",
            "model_provider = \"only\"
",
            "
[model_providers.only]
",
            "base_url = \"https://only.invalid/v1\"
",
        ),
    );

    ProviderService::switch(&state, AppType::Codex, "only").expect("second switch");

    let after = read_codex_config(home);
    // 合成取自磁盘当前内容，而不是数据库里的旧片段
    assert!(after.contains("from-disk"));
    assert!(!after.contains("stale"));
}
