use k_switch_lib::{compose_layered_config, split_provider_config, AppType, ConfigSource};
use serde_json::json;

#[test]
fn claude_routing_holds_only_its_endpoint_and_authentication_env() {
    let config = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "https://example.invalid",
            "ANTHROPIC_AUTH_TOKEN": "placeholder-token",
            "CLAUDE_CODE_EFFORT_LEVEL": "max",
            "ENABLE_TOOL_SEARCH": "true"
        },
        "includeCoAuthoredBy": false,
        "hooks": { "PreToolUse": [] }
    });

    let (routing, common) = split_provider_config(&AppType::Claude, &config);

    assert_eq!(
        routing["env"]["ANTHROPIC_BASE_URL"],
        "https://example.invalid"
    );
    assert_eq!(routing["env"]["ANTHROPIC_AUTH_TOKEN"], "placeholder-token");
    assert!(routing["env"].get("CLAUDE_CODE_EFFORT_LEVEL").is_none());
    assert!(routing.get("hooks").is_none());

    // 同一个 env 表里的非路由项留在通用配置
    assert_eq!(common["env"]["CLAUDE_CODE_EFFORT_LEVEL"], "max");
    assert_eq!(common["env"]["ENABLE_TOOL_SEARCH"], "true");
    assert!(common["env"].get("ANTHROPIC_BASE_URL").is_none());
    assert_eq!(common["includeCoAuthoredBy"], false);
    assert!(common["hooks"]["PreToolUse"].is_array());
}

#[test]
fn gemini_routing_holds_only_its_endpoint_and_authentication_env() {
    let config = json!({
        "env": {
            "GEMINI_API_KEY": "placeholder-key",
            "GOOGLE_GEMINI_BASE_URL": "https://example.invalid",
            "SOME_OTHER": "keep"
        },
        "theme": "dark"
    });

    let (routing, common) = split_provider_config(&AppType::Gemini, &config);

    assert_eq!(routing["env"]["GEMINI_API_KEY"], "placeholder-key");
    assert_eq!(
        routing["env"]["GOOGLE_GEMINI_BASE_URL"],
        "https://example.invalid"
    );
    assert!(routing["env"].get("SOME_OTHER").is_none());

    assert_eq!(common["env"]["SOME_OTHER"], "keep");
    assert_eq!(common["theme"], "dark");
}

#[test]
fn an_env_table_with_only_routing_entries_leaves_no_empty_common_table() {
    let config = json!({
        "env": { "ANTHROPIC_BASE_URL": "https://example.invalid" }
    });

    let (routing, common) = split_provider_config(&AppType::Claude, &config);

    assert_eq!(
        routing["env"]["ANTHROPIC_BASE_URL"],
        "https://example.invalid"
    );
    assert!(common.get("env").is_none());
}

#[test]
fn claude_composition_reports_nested_routing_and_common_sources() {
    let routing = json!({ "env": { "ANTHROPIC_BASE_URL": "https://example.invalid" } });
    let common = json!({ "env": { "CLAUDE_CODE_EFFORT_LEVEL": "max" }, "theme": "dark" });

    let layered = compose_layered_config(&routing, &common, None);

    assert_eq!(
        layered.merged["env"]["ANTHROPIC_BASE_URL"],
        "https://example.invalid"
    );
    assert_eq!(layered.merged["env"]["CLAUDE_CODE_EFFORT_LEVEL"], "max");
    assert_eq!(layered.merged["theme"], "dark");

    let source_of = |path: &str| {
        layered
            .provenance
            .iter()
            .find(|entry| entry.path == path)
            .map(|entry| entry.source.clone())
    };
    assert_eq!(
        source_of("env.ANTHROPIC_BASE_URL"),
        Some(ConfigSource::Routing)
    );
    assert_eq!(
        source_of("env.CLAUDE_CODE_EFFORT_LEVEL"),
        Some(ConfigSource::Common)
    );
    assert_eq!(source_of("theme"), Some(ConfigSource::Common));
}

#[test]
fn each_application_keeps_an_independent_routing_boundary() {
    let config = json!({ "env": { "ANTHROPIC_BASE_URL": "https://example.invalid" } });

    let (claude_routing, _) = split_provider_config(&AppType::Claude, &config);
    let (gemini_routing, gemini_common) = split_provider_config(&AppType::Gemini, &config);

    assert!(claude_routing["env"].get("ANTHROPIC_BASE_URL").is_some());
    // Gemini 不认识 Anthropic 的端点变量，它属于 Gemini 的通用配置
    assert!(gemini_routing.get("env").is_none());
    assert!(gemini_common["env"].get("ANTHROPIC_BASE_URL").is_some());
}
