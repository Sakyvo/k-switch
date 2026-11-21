use std::fs;

use k_switch_lib::{
    compose_layered_config, read_live_common_config, split_provider_config, AppType, ConfigSource,
};
use serde_json::json;

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

#[test]
fn codex_routing_holds_only_the_provider_definition_and_pointer() {
    let config = json!({
        "model_provider": "custom",
        "model_providers": {
            "custom": { "base_url": "https://example.invalid/v1", "wire_api": "responses" }
        },
        "model": "gpt-5.6-sol",
        "model_reasoning_effort": "high",
        "mcp_servers": { "ctx": { "command": "npx" } }
    });

    let (routing, common) = split_provider_config(&AppType::Codex, &config);

    assert_eq!(routing["model_provider"], "custom");
    assert_eq!(
        routing["model_providers"]["custom"]["base_url"],
        "https://example.invalid/v1"
    );
    assert!(routing.get("model").is_none());
    assert!(routing.get("mcp_servers").is_none());

    assert_eq!(common["model"], "gpt-5.6-sol");
    assert_eq!(common["model_reasoning_effort"], "high");
    assert_eq!(common["mcp_servers"]["ctx"]["command"], "npx");
    assert!(common.get("model_provider").is_none());
    assert!(common.get("model_providers").is_none());
}

#[test]
fn an_unrecognized_field_is_treated_as_common_configuration() {
    let config = json!({
        "model_provider": "custom",
        "some_future_field": { "nested": true }
    });

    let (routing, common) = split_provider_config(&AppType::Codex, &config);

    assert!(routing.get("some_future_field").is_none());
    assert_eq!(common["some_future_field"]["nested"], true);
}

#[test]
fn composition_reports_the_source_layer_of_every_entry() {
    let routing = json!({ "model_provider": "custom" });
    let common = json!({ "model": "gpt-5.6-sol", "mcp_servers": { "ctx": {} } });

    let layered = compose_layered_config(&routing, &common, None);

    assert_eq!(layered.merged["model_provider"], "custom");
    assert_eq!(layered.merged["model"], "gpt-5.6-sol");

    let source_of = |path: &str| {
        layered
            .provenance
            .iter()
            .find(|entry| entry.path == path)
            .map(|entry| entry.source.clone())
    };
    assert_eq!(source_of("model_provider"), Some(ConfigSource::Routing));
    assert_eq!(source_of("model"), Some(ConfigSource::Common));
    // 表类条目按叶子路径标注来源，便于界面逐行着色
    assert_eq!(source_of("mcp_servers.ctx"), Some(ConfigSource::Common));
}

#[test]
fn a_residual_conflict_resolves_in_favour_of_provider_routing() {
    let routing = json!({ "model_provider": "custom" });
    let common = json!({ "model_provider": "sneaky" });

    let layered = compose_layered_config(&routing, &common, None);

    assert_eq!(layered.merged["model_provider"], "custom");
}

#[test]
fn a_null_value_is_an_ordinary_configuration_value() {
    let routing = json!({ "model_provider": "custom" });
    let common = json!({ "notify": null });

    let layered = compose_layered_config(&routing, &common, None);

    assert!(layered.merged.get("notify").is_some());
    assert!(layered.merged["notify"].is_null());
}

#[test]
fn selecting_no_common_configuration_yields_routing_only() {
    let routing = json!({ "model_provider": "custom" });

    let layered = compose_layered_config(&routing, &json!({}), None);

    assert_eq!(layered.merged, json!({ "model_provider": "custom" }));
}

#[test]
fn the_live_common_configuration_is_read_from_disk_without_routing_fields() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let codex = home.join(".codex");
    fs::create_dir_all(&codex).expect("create codex dir");
    fs::write(
        codex.join("config.toml"),
        concat!(
            "model_provider = \"custom\"\n",
            "model = \"gpt-5.6-sol\"\n",
            "\n[model_providers.custom]\n",
            "base_url = \"https://example.invalid/v1\"\n",
            "\n[mcp_servers.ctx]\n",
            "command = \"npx\"\n",
        ),
    )
    .expect("write codex config");

    let common = read_live_common_config(&AppType::Codex).expect("read live common config");

    assert_eq!(common["model"], "gpt-5.6-sol");
    assert_eq!(common["mcp_servers"]["ctx"]["command"], "npx");
    assert!(common.get("model_provider").is_none());
    assert!(common.get("model_providers").is_none());
}

#[test]
fn a_missing_harness_configuration_reads_as_an_empty_common_configuration() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();

    let common = read_live_common_config(&AppType::Codex).expect("read live common config");

    assert_eq!(common, json!({}));
}

#[test]
fn saving_the_live_common_configuration_preserves_the_provider_route() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let codex = home.join(".codex");
    fs::create_dir_all(&codex).expect("create codex dir");
    fs::write(
        codex.join("config.toml"),
        concat!(
            "model_provider = \"custom\"\n",
            "model = \"old-model\"\n",
            "\n[model_providers.custom]\n",
            "base_url = \"https://example.invalid/v1\"\n",
        ),
    )
    .expect("write codex config");

    k_switch_lib::save_live_common_config(
        &AppType::Codex,
        &json!({ "model": "new-model", "model_reasoning_effort": "high" }),
    )
    .expect("save live common config");

    let live = k_switch_lib::read_live_config(&AppType::Codex).expect("read live config");

    // 通用部分被改写
    assert_eq!(live["model"], "new-model");
    assert_eq!(live["model_reasoning_effort"], "high");
    // 路由部分原样保留
    assert_eq!(live["model_provider"], "custom");
    assert_eq!(
        live["model_providers"]["custom"]["base_url"],
        "https://example.invalid/v1"
    );
}

#[test]
fn saving_the_live_common_configuration_drops_removed_common_keys() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let codex = home.join(".codex");
    fs::create_dir_all(&codex).expect("create codex dir");
    fs::write(
        codex.join("config.toml"),
        "model_provider = \"custom\"\nmodel = \"old\"\nnotify = [\"x\"]\n",
    )
    .expect("write codex config");

    k_switch_lib::save_live_common_config(&AppType::Codex, &json!({ "model": "kept" }))
        .expect("save live common config");

    let live = k_switch_lib::read_live_config(&AppType::Codex).expect("read live config");

    assert_eq!(live["model"], "kept");
    assert!(live.get("notify").is_none());
    assert_eq!(live["model_provider"], "custom");
}

#[test]
fn saving_the_live_common_configuration_preserves_disk_key_order() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let codex = home.join(".codex");
    fs::create_dir_all(&codex).expect("create codex dir");
    // 磁盘原序：model_provider（路由）、notify（通用）、model（通用）、[model_providers]
    fs::write(
        codex.join("config.toml"),
        concat!(
            "model_provider = \"custom\"\n",
            "notify = [\"x\"]\n",
            "model = \"old\"\n",
            "\n[model_providers.custom]\n",
            "base_url = \"https://example.invalid/v1\"\n",
        ),
    )
    .expect("write config");

    k_switch_lib::save_live_common_config(
        &AppType::Codex,
        &json!({ "notify": ["x"], "model": "new-model" }),
    )
    .expect("save live common config");

    let text = fs::read_to_string(codex.join("config.toml")).expect("read saved config");
    // 保存后键序与原磁盘一致:model_provider 仍在最前,notify 在 model 之前。
    let mp = text.find("model_provider").expect("model_provider");
    let notify = text.find("notify").expect("notify");
    let model = text.find("model = ").expect("model");
    let providers = text.find("[model_providers").expect("model_providers");
    assert!(
        mp < notify && notify < model && model < providers,
        "保存后的字段顺序不该被重排；原文: {text}"
    );

    // 回读不会报「外部修改」意味着序列化引擎稳定
    let read_back = k_switch_lib::read_live_config(&AppType::Codex).expect("read back");
    assert_eq!(read_back["model"], "new-model");
    assert_eq!(read_back["notify"], json!(["x"]));
}

#[test]
fn splitting_a_config_text_returns_both_layers_in_their_native_format() {
    let text = concat!(
        "model_provider = \"custom\"\n",
        "model = \"gpt-5.6-sol\"\n",
        "\n[model_providers.custom]\n",
        "base_url = \"https://example.invalid/v1\"\n",
    );

    let split = k_switch_lib::split_config_text(&AppType::Codex, text).expect("split config text");

    assert_eq!(split.routing["model_provider"], "custom");
    assert_eq!(split.common["model"], "gpt-5.6-sol");
    assert!(split.routing_text.contains("model_provider"));
    assert!(split.routing_text.contains("base_url"));
    assert!(!split.routing_text.contains("gpt-5.6-sol"));
    assert!(split.common_text.contains("gpt-5.6-sol"));
    assert!(!split.common_text.contains("base_url"));
}

#[test]
fn splitting_empty_text_yields_two_empty_layers() {
    let split = k_switch_lib::split_config_text(&AppType::Codex, "   ").expect("split empty text");

    assert_eq!(split.routing, json!({}));
    assert_eq!(split.common, json!({}));
}

#[test]
fn merging_the_two_layers_reproduces_a_complete_configuration() {
    let routing_text = "model_provider = \"custom\"\n\n[model_providers.custom]\nbase_url = \"https://example.invalid/v1\"\n";
    let common_text = "model = \"gpt-5.6-sol\"\n\n[mcp_servers.ctx]\ncommand = \"npx\"\n";

    let merged = k_switch_lib::merge_config_text(&AppType::Codex, routing_text, common_text)
        .expect("merge config text");

    let split = k_switch_lib::split_config_text(&AppType::Codex, &merged).expect("split merged");
    assert_eq!(split.routing["model_provider"], "custom");
    assert_eq!(split.common["model"], "gpt-5.6-sol");
    assert_eq!(split.common["mcp_servers"]["ctx"]["command"], "npx");
}

#[test]
fn an_external_change_to_the_harness_configuration_is_observed() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    let codex = home.join(".codex");
    fs::create_dir_all(&codex).expect("create codex dir");
    fs::write(codex.join("config.toml"), "model = \"before\"\n").expect("write config");

    let (tx, rx) = std::sync::mpsc::channel();
    let watcher = k_switch_lib::LiveConfigWatcher::watch(AppType::Codex, move || {
        let _ = tx.send(());
    })
    .expect("start live config watcher");

    fs::write(codex.join("config.toml"), "model = \"after\"\n").expect("rewrite config");

    rx.recv_timeout(std::time::Duration::from_secs(10))
        .expect("external harness change observed");

    drop(watcher);
}

#[test]
fn top_level_model_provider_info_fields_classify_by_layering_for_codex() {
    // 顶层出现的 ModelProviderInfo 字段有两种:
    // - 影响「谁是服务商」的 base_url/experimental_bearer_token/wire_api/requires_openai_auth 归路由
    // - request_max_retries / stream_max_retries / stream_idle_timeout_ms 放顶层上游 Codex 会静默忽略,
    //   分类为通用层,不滲进 split 的路由侧
    let config = json!({
        "model_provider": "custom",
        "base_url": "https://anyrouter.top/v1",
        "experimental_bearer_token": "sk-secret",
        "wire_api": "responses",
        "requires_openai_auth": true,
        "request_max_retries": 6,
        "stream_max_retries": 12,
        "stream_idle_timeout_ms": 600000,
        "model": "gpt-5.6-sol",
        "approval": { "policy": "never" }
    });

    let (routing, common) = split_provider_config(&AppType::Codex, &config);

    assert_eq!(routing["base_url"], "https://anyrouter.top/v1");
    assert_eq!(routing["experimental_bearer_token"], "sk-secret");
    assert_eq!(routing["wire_api"], "responses");
    assert_eq!(routing["requires_openai_auth"], true);

    assert!(common.get("base_url").is_none());
    assert!(common.get("wire_api").is_none());
    assert_eq!(common["model"], "gpt-5.6-sol");
    assert_eq!(common["approval"]["policy"], "never");
    assert_eq!(common["request_max_retries"], 6);
    assert_eq!(common["stream_max_retries"], 12);
    assert_eq!(common["stream_idle_timeout_ms"], 600000);
}
