use std::fs;

use k_switch_lib::{compose_layered_config, read_live_common_config, AppType, ConfigSource};
use serde_json::json;

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

#[test]
fn the_proxy_overlay_is_never_absorbed_into_the_default_common_configuration() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    // 代理接管期间，磁盘上的端点与凭据是 Lite 的占位值
    let codex = home.join(".codex");
    fs::create_dir_all(&codex).expect("create codex dir");
    fs::write(
        codex.join("config.toml"),
        concat!(
            "model_provider = \"cc-switch-proxy\"\n",
            "model = \"gpt-5.6-sol\"\n",
            "\n[model_providers.cc-switch-proxy]\n",
            "base_url = \"http://127.0.0.1:15731/codex\"\n",
            "env_key = \"PROXY_MANAGED_TOKEN\"\n",
        ),
    )
    .expect("write taken-over codex config");

    let common = read_live_common_config(&AppType::Codex).expect("read live common config");

    // 代理地址、占位 token、所有权标记都属于路由层，不会进入通用配置
    let rendered = serde_json::to_string(&common).expect("serialize common");
    assert!(!rendered.contains("127.0.0.1:15731"));
    assert!(!rendered.contains("PROXY_MANAGED"));
    assert!(!rendered.contains("cc-switch-proxy"));
    // 接管期间外部改动的非路由字段照常被发现
    assert_eq!(common["model"], "gpt-5.6-sol");
}

#[test]
fn a_field_changed_externally_during_takeover_is_still_discovered() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let codex = home.join(".codex");
    fs::create_dir_all(&codex).expect("create codex dir");
    fs::write(
        codex.join("config.toml"),
        concat!(
            "model_provider = \"cc-switch-proxy\"\n",
            "model_reasoning_effort = \"set-during-takeover\"\n",
            "\n[model_providers.cc-switch-proxy]\n",
            "base_url = \"http://127.0.0.1:15731/codex\"\n",
        ),
    )
    .expect("write config");

    let common = read_live_common_config(&AppType::Codex).expect("read live common config");

    assert_eq!(common["model_reasoning_effort"], "set-during-takeover");
}

#[test]
fn the_merged_view_marks_the_local_route_overlay_distinctly() {
    let routing = json!({ "model_provider": "custom" });
    let common = json!({ "model": "gpt-5.6-sol" });
    let overlay = json!({ "model_provider": "cc-switch-proxy" });

    let layered = compose_layered_config(&routing, &common, Some(&overlay));

    assert_eq!(layered.merged["model_provider"], "cc-switch-proxy");
    let source_of = |path: &str| {
        layered
            .provenance
            .iter()
            .find(|entry| entry.path == path)
            .map(|entry| entry.source.clone())
    };
    assert_eq!(
        source_of("model_provider"),
        Some(ConfigSource::LocalRouteOverlay)
    );
    assert_eq!(source_of("model"), Some(ConfigSource::Common));
}

#[test]
fn the_overlay_is_not_part_of_either_saveable_layer() {
    let routing = json!({ "model_provider": "custom" });
    let common = json!({ "model": "gpt-5.6-sol" });
    let overlay = json!({ "model_provider": "cc-switch-proxy" });

    let layered = compose_layered_config(&routing, &common, Some(&overlay));

    // 两个可保存层保持原样，覆盖只作用于最终写入结果
    assert_eq!(layered.routing["model_provider"], "custom");
    assert!(layered.common.get("model_provider").is_none());
}
