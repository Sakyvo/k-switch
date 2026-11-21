use k_switch_lib::{classify_common_config, AppType};

fn errors(app: &AppType, content: &str) -> Vec<String> {
    classify_common_config(app, content)
        .expect("classify")
        .errors
        .into_iter()
        .map(|issue| issue.path)
        .collect()
}

#[test]
fn invalid_syntax_is_a_blocking_error() {
    let outcome = classify_common_config(&AppType::Codex, "this is not = valid toml [");
    assert!(outcome.is_err());
}

#[test]
fn common_configuration_touching_a_routing_path_is_rejected() {
    let content = concat!(
        "model = \"gpt-5.6-sol\"\n",
        "model_provider = \"custom\"\n",
        "\n[model_providers.custom]\n",
        "base_url = \"https://example.invalid/v1\"\n",
    );

    let blocked = errors(&AppType::Codex, content);

    assert!(blocked.contains(&"model_provider".to_string()));
    assert!(blocked.contains(&"model_providers".to_string()));
    assert!(!blocked.contains(&"model".to_string()));
}

#[test]
fn an_mcp_environment_block_is_allowed() {
    let content = concat!(
        "[mcp_servers.fastctx]\n",
        "command = \"fastctx\"\n",
        "\n[mcp_servers.fastctx.env]\n",
        "FASTCTX_TOKEN_BUDGET = \"54000\"\n",
        "FASTCTX_GREP_TOKEN_BUDGET = \"10800\"\n",
    );

    assert!(errors(&AppType::Codex, content).is_empty());
}

#[test]
fn a_third_party_mcp_token_is_allowed() {
    let content = concat!(
        "[mcp_servers.tavily.env]\n",
        "TAVILY_API_KEY = \"placeholder-key\"\n",
    );

    assert!(errors(&AppType::Codex, content).is_empty());
}

#[test]
fn a_secret_looking_name_in_an_unknown_namespace_is_allowed() {
    let content = "[some_future_tool]\nservice_secret = \"placeholder\"\n";

    assert!(errors(&AppType::Codex, content).is_empty());
}

#[test]
fn claude_common_configuration_may_not_carry_its_routing_env() {
    let content = r#"{"env":{"ANTHROPIC_BASE_URL":"https://example.invalid","CLAUDE_CODE_EFFORT_LEVEL":"max"}}"#;

    let blocked = errors(&AppType::Claude, content);

    assert!(blocked.contains(&"env.ANTHROPIC_BASE_URL".to_string()));
    assert!(!blocked
        .iter()
        .any(|path| path.contains("CLAUDE_CODE_EFFORT_LEVEL")));
}

#[test]
fn a_numeric_token_budget_is_allowed() {
    let content = "[mcp_servers.fastctx.env]\nFASTCTX_TOKEN_BUDGET = 54000\n";

    assert!(errors(&AppType::Codex, content).is_empty());
}

#[test]
fn an_empty_common_configuration_is_valid() {
    let outcome = classify_common_config(&AppType::Codex, "").expect("classify");

    assert!(outcome.errors.is_empty());
}

#[test]
fn top_level_retry_and_timeout_fields_are_general_codex_configuration() {
    let content = concat!(
        "request_max_retries = 6\n",
        "stream_max_retries = 12\n",
        "stream_idle_timeout_ms = 600000\n",
    );

    assert!(errors(&AppType::Codex, content).is_empty());
}

#[test]
fn codex_routing_violations_remain_blocking_errors() {
    for field in [
        "base_url",
        "wire_api",
        "experimental_bearer_token",
        "requires_openai_auth",
    ] {
        let content = format!("{field} = \"https://example.invalid/v1\"\n");
        let outcome = classify_common_config(&AppType::Codex, &content).expect("classify");
        assert!(
            outcome.errors.iter().any(|issue| issue.path == field),
            "预期 {field} 仍然被拒"
        );
    }
}
