use std::fs;

use k_switch_lib::{aggregate_mcp, discover_mcp, AppType, McpDiscoveryWatcher};

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

fn write_claude_mcp(home: &std::path::Path, body: &str) {
    fs::write(home.join(".claude.json"), body).expect("write ~/.claude.json");
}

fn write_codex_mcp(home: &std::path::Path, body: &str) {
    let dir = home.join(".codex");
    fs::create_dir_all(&dir).expect("create codex dir");
    fs::write(dir.join("config.toml"), body).expect("write config.toml");
}

#[test]
fn an_mcp_server_written_into_an_application_config_is_discovered() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_claude_mcp(
        home,
        r#"{"mcpServers":{"context7":{"command":"npx","args":["-y","ctx"]}}}"#,
    );

    let items = discover_mcp().expect("discover mcp");
    let context7 = items
        .iter()
        .find(|i| i.name == "context7")
        .expect("claude mcp discovered");

    assert_eq!(context7.app, AppType::Claude);
    assert!(context7.config_path.ends_with(".claude.json"));
}

#[test]
fn identical_servers_across_applications_aggregate_into_one_variant() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_claude_mcp(home, r#"{"mcpServers":{"shared":{"command":"run-me"}}}"#);
    write_codex_mcp(home, "[mcp_servers.shared]\ncommand = \"run-me\"\n");

    let variants = aggregate_mcp(discover_mcp().expect("discover mcp"));
    let shared: Vec<_> = variants.iter().filter(|v| v.name == "shared").collect();

    assert_eq!(shared.len(), 1);
    let apps: Vec<AppType> = shared[0].instances.iter().map(|i| i.app.clone()).collect();
    assert!(apps.contains(&AppType::Claude));
    assert!(apps.contains(&AppType::Codex));
}

#[test]
fn same_name_servers_with_different_content_stay_two_variants() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_claude_mcp(home, r#"{"mcpServers":{"ctx":{"command":"claude-run"}}}"#);
    write_codex_mcp(home, "[mcp_servers.ctx]\ncommand = \"codex-run\"\n");

    let variants = aggregate_mcp(discover_mcp().expect("discover mcp"));
    let ctx: Vec<_> = variants.iter().filter(|v| v.name == "ctx").collect();

    assert_eq!(ctx.len(), 2);
    assert!(ctx.iter().all(|v| v.instances.len() == 1));
}

#[test]
fn absent_application_configs_yield_no_servers_and_create_nothing() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let items = discover_mcp().expect("discover mcp");

    assert!(items.is_empty());
    assert!(!home.join(".claude.json").exists());
    assert!(!home.join(".codex").join("config.toml").exists());
}

#[test]
fn an_mcp_environment_block_is_preserved_verbatim() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_codex_mcp(
        home,
        "[mcp_servers.fastctx]\ncommand = \"fastctx\"\n\n[mcp_servers.fastctx.env]\nFASTCTX_TOKEN_BUDGET = \"54000\"\n",
    );

    let items = discover_mcp().expect("discover mcp");
    let fastctx = items
        .iter()
        .find(|i| i.name == "fastctx")
        .expect("codex mcp discovered");

    assert_eq!(
        fastctx.server["env"]["FASTCTX_TOKEN_BUDGET"],
        serde_json::json!("54000")
    );
}

#[test]
fn every_supported_application_is_scanned_for_mcp() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_claude_mcp(home, r#"{"mcpServers":{"from-claude":{"command":"a"}}}"#);
    write_codex_mcp(home, "[mcp_servers.from-codex]\ncommand = \"b\"\n");

    let gemini = home.join(".gemini");
    fs::create_dir_all(&gemini).expect("create gemini dir");
    fs::write(
        gemini.join("settings.json"),
        r#"{"mcpServers":{"from-gemini":{"command":"c"}}}"#,
    )
    .expect("write gemini settings");

    let opencode = home.join(".config").join("opencode");
    fs::create_dir_all(&opencode).expect("create opencode dir");
    fs::write(
        opencode.join("opencode.json"),
        r#"{"mcp":{"from-opencode":{"type":"local","command":["d"]}}}"#,
    )
    .expect("write opencode config");

    let hermes = home.join(".hermes");
    fs::create_dir_all(&hermes).expect("create hermes dir");
    fs::write(
        hermes.join("config.yaml"),
        "mcpServers:\n  from-hermes:\n    command: e\n",
    )
    .expect("write hermes config");

    let items = discover_mcp().expect("discover mcp");
    let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();

    assert!(names.contains(&"from-claude"));
    assert!(names.contains(&"from-codex"));
    assert!(names.contains(&"from-gemini"));
    assert!(names.contains(&"from-opencode"));
    assert!(names.contains(&"from-hermes"));
}

#[test]
fn openclaw_is_not_scanned_for_mcp() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let openclaw = home.join(".openclaw");
    fs::create_dir_all(&openclaw).expect("create openclaw dir");
    fs::write(
        openclaw.join("config.json"),
        r#"{"mcpServers":{"from-openclaw":{"command":"x"}}}"#,
    )
    .expect("write openclaw config");

    let items = discover_mcp().expect("discover mcp");

    assert!(items.iter().all(|i| i.name != "from-openclaw"));
}

#[test]
fn an_aggregated_variant_reports_the_holding_configuration_file_per_application() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_claude_mcp(home, r#"{"mcpServers":{"paths":{"command":"same"}}}"#);
    write_codex_mcp(home, "[mcp_servers.paths]\ncommand = \"same\"\n");

    let variants = aggregate_mcp(discover_mcp().expect("discover mcp"));
    let paths = variants
        .iter()
        .find(|v| v.name == "paths")
        .expect("aggregated variant");

    let files: Vec<String> = paths
        .instances
        .iter()
        .map(|i| i.config_path.to_string_lossy().to_string())
        .collect();
    assert!(files.iter().any(|f| f.ends_with(".claude.json")));
    assert!(files.iter().any(|f| f.ends_with("config.toml")));
}

#[test]
fn an_external_mcp_change_is_observed_while_the_watcher_is_active() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_claude_mcp(home, r#"{"mcpServers":{}}"#);

    let (tx, rx) = std::sync::mpsc::channel();
    let watcher = McpDiscoveryWatcher::watch(move || {
        let _ = tx.send(());
    })
    .expect("start mcp watcher");

    write_claude_mcp(home, r#"{"mcpServers":{"late":{"command":"z"}}}"#);

    rx.recv_timeout(std::time::Duration::from_secs(10))
        .expect("external mcp change observed");

    drop(watcher);
}

#[test]
fn dropping_the_mcp_watcher_stops_further_notifications() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_claude_mcp(home, r#"{"mcpServers":{}}"#);

    let (tx, rx) = std::sync::mpsc::channel();
    let watcher = McpDiscoveryWatcher::watch(move || {
        let _ = tx.send(());
    })
    .expect("start mcp watcher");
    drop(watcher);

    write_claude_mcp(home, r#"{"mcpServers":{"ignored":{"command":"z"}}}"#);

    assert!(rx.recv_timeout(std::time::Duration::from_secs(2)).is_err());
}

#[test]
fn claude_desktop_is_discovered_as_a_secondary_compatibility_target() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let dir = home.join("AppData").join("Roaming").join("Claude");
    fs::create_dir_all(&dir).expect("create claude desktop dir");
    fs::write(
        dir.join("claude_desktop_config.json"),
        r#"{"mcpServers":{"desktop-only":{"command":"desk"}}}"#,
    )
    .expect("write claude desktop config");

    let items = discover_mcp().expect("discover mcp");
    let desktop = items
        .iter()
        .find(|i| i.name == "desktop-only")
        .expect("claude desktop mcp discovered");

    assert_eq!(desktop.app, AppType::ClaudeDesktop);
    assert!(desktop.config_path.ends_with("claude_desktop_config.json"));
}
