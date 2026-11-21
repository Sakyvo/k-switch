//! 097：MCP 行操作磁盘直行（ADR-0013）集成测试。
//! 每个 #[serial] 用独立临时 HOME（CC_SWITCH_TEST_HOME）+ 内存数据库。

use k_switch_lib::{AppState, AppType, Database, McpService};
use serde_json::json;
use serial_test::serial;
use std::sync::Arc;

struct TestHome {
    _tmp: tempfile::TempDir,
    home: std::path::PathBuf,
    state: AppState,
    db: Arc<Database>,
}

fn setup() -> TestHome {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().to_path_buf();
    std::env::set_var("CC_SWITCH_TEST_HOME", &home);
    let db = Arc::new(Database::memory().expect("create Lite database"));
    let state = AppState::new(db.clone());
    TestHome {
        _tmp: tmp,
        home,
        state,
        db,
    }
}

impl Drop for TestHome {
    fn drop(&mut self) {
        std::env::remove_var("CC_SWITCH_TEST_HOME");
    }
}

impl TestHome {
    fn write(&self, rel: &str, content: &str) {
        let path = self.home.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.home.join(rel)).unwrap()
    }
}

fn ctx7_spec() -> serde_json::Value {
    json!({"command": "npx", "args": ["-y", "@upstash/context7-mcp"]})
}

#[serial]
#[test]
fn disable_removes_entry_from_claude_config_and_lazily_archives_spec() {
    let env = setup();
    env.write(
        ".claude.json",
        &json!({"mcpServers": {"context7": {"type": "stdio", "command": "npx", "args": ["-y", "@upstash/context7-mcp"]}}})
            .to_string(),
    );

    McpService::toggle_instance(
        &env.state,
        &AppType::Claude,
        "context7",
        false,
        &ctx7_spec(),
    )
    .unwrap();

    // 磁盘条目已移除，但 mcpServers 其余结构保留
    let v: serde_json::Value = serde_json::from_str(&env.read(".claude.json")).unwrap();
    assert!(v["mcpServers"].get("context7").is_none());

    // 惰性建档回收站：spec 副本留存、该应用标记为关
    let servers = env.db.get_all_mcp_servers().unwrap();
    let record = servers.get("context7").expect("惰性建档的回收站记录");
    assert!(!record.apps.claude);
    assert_eq!(record.server["command"], json!("npx"));
    assert_eq!(
        record.server["args"],
        json!(["-y", "@upstash/context7-mcp"])
    );
}

#[serial]
#[test]
fn enable_writes_entry_into_existing_codex_config() {
    let env = setup();
    env.write(".codex/config.toml", "[mcp_servers]\n");

    McpService::toggle_instance(
        &env.state,
        &AppType::Codex,
        "context7",
        true,
        &json!({"type": "stdio", "command": "npx", "args": ["-y", "@upstash/context7-mcp"], "enabled": true}),
    )
    .unwrap();

    let text = env.read(".codex/config.toml");
    assert!(
        text.contains("mcp_servers.context7"),
        "条目应写入 config.toml: {text}"
    );
    assert!(text.contains("npx"));
    // UI 辅助字段不落盘
    assert!(
        !text.contains("enabled"),
        "辅助字段不写入 harness 配置: {text}"
    );

    let servers = env.db.get_all_mcp_servers().unwrap();
    let record = servers.get("context7").expect("建档记录");
    assert!(record.apps.codex);
}

#[serial]
#[test]
fn enable_on_missing_app_config_errors_and_does_not_create_files_or_records() {
    let env = setup();

    let err = McpService::toggle_instance(
        &env.state,
        &AppType::Gemini,
        "tavily",
        true,
        &json!({"command": "npx"}),
    );
    assert!(err.is_err(), "目标应用配置缺失时必须明确失败，不得静默");

    assert!(!env.home.join(".gemini").exists(), "不得创建缺失配置");
    assert!(env
        .db
        .get_all_mcp_servers()
        .unwrap()
        .get("tavily")
        .is_none());
}

#[serial]
#[test]
fn disable_does_not_touch_other_apps_configs() {
    let env = setup();
    env.write(
        ".claude.json",
        &json!({"mcpServers": {"shared": {"command": "npx", "args": ["s"]}}}).to_string(),
    );
    let codex_before = "[mcp_servers.shared]\ncommand = \"npx\"\nargs = [\"s\"]\n";
    env.write(".codex/config.toml", codex_before);

    McpService::toggle_instance(
        &env.state,
        &AppType::Claude,
        "shared",
        false,
        &json!({"command": "npx", "args": ["s"]}),
    )
    .unwrap();

    assert_eq!(
        env.read(".codex/config.toml"),
        codex_before,
        "不得改动其他应用配置"
    );
    let v: serde_json::Value = serde_json::from_str(&env.read(".claude.json")).unwrap();
    assert!(v["mcpServers"].get("shared").is_none());
}

#[serial]
#[test]
fn disable_last_instance_keeps_recycle_record_for_future_reenable() {
    let env = setup();
    env.write(
        ".claude.json",
        &json!({"mcpServers": {"ctx": {"command": "npx", "args": ["c"]}}}).to_string(),
    );

    McpService::toggle_instance(
        &env.state,
        &AppType::Claude,
        "ctx",
        false,
        &json!({"command": "npx", "args": ["c"]}),
    )
    .unwrap();

    // 唯一实例灭灯：行从磁盘消失，数据库副本仍在（回收站）
    let servers = env.db.get_all_mcp_servers().unwrap();
    let record = servers.get("ctx").expect("回收站记录应保留");
    assert_eq!(record.server["args"], json!(["c"]));
    assert!(!record.apps.claude && !record.apps.codex && !record.apps.gemini);
}
