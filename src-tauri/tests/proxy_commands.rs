use k_switch_lib::{
    get_claude_settings_path, get_codex_auth_path, get_codex_config_path, Provider,
};
use serde_json::json;
use std::net::TcpListener;

#[path = "support.rs"]
mod support;
use support::{create_test_state, ensure_test_home, reset_test_fs, test_mutex};

fn claude_ownership(status: impl serde::Serialize) -> Option<String> {
    serde_json::to_value(status).expect("serialize takeover status")["claudeOwnership"]
        .as_str()
        .map(str::to_string)
}

// 测试使用 Mutex 进行串行化，跨 await 持锁是预期行为
#[allow(clippy::await_holding_lock)]
#[tokio::test]
async fn claude_takeover_writes_lite_marker_and_configured_address() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    let provider = Provider::with_id(
        "claude-provider".to_string(),
        "Claude provider".to_string(),
        json!({
            "env": {
                "ANTHROPIC_BASE_URL": "https://provider.example",
                "ANTHROPIC_AUTH_TOKEN": "sentinel-token"
            }
        }),
        None,
    );
    state
        .db
        .save_provider("claude", &provider)
        .expect("save provider");
    state
        .db
        .set_current_provider("claude", &provider.id)
        .expect("set current provider");

    let settings_path = get_claude_settings_path();
    std::fs::create_dir_all(settings_path.parent().expect("settings parent"))
        .expect("create Claude directory");
    std::fs::write(
        &settings_path,
        serde_json::to_vec_pretty(&provider.settings_config).expect("serialize settings"),
    )
    .expect("write Claude settings");

    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("reserve test port");
    let port = listener.local_addr().expect("read test port").port();
    drop(listener);
    let mut proxy_config = state.db.get_proxy_config().await.expect("get proxy config");
    proxy_config.listen_address = "127.0.0.1".to_string();
    proxy_config.listen_port = port;
    state
        .db
        .update_proxy_config(proxy_config)
        .await
        .expect("configure proxy");

    state
        .proxy_service
        .set_takeover_for_app("claude", true)
        .await
        .expect("enable Claude takeover");
    let live: serde_json::Value =
        k_switch_lib::read_json_file(&settings_path).expect("read taken-over settings");
    let env = live
        .get("env")
        .and_then(|value| value.as_object())
        .expect("taken-over env");
    let address = env
        .get("ANTHROPIC_BASE_URL")
        .and_then(|value| value.as_str())
        .expect("taken-over proxy address")
        .to_string();
    let marker = env
        .get("ANTHROPIC_AUTH_TOKEN")
        .and_then(|value| value.as_str())
        .expect("taken-over token marker")
        .to_string();

    state
        .proxy_service
        .set_takeover_for_app("claude", false)
        .await
        .expect("disable Claude takeover");

    assert_eq!(address, format!("http://127.0.0.1:{port}"));
    assert_eq!(marker, "CC_SWITCH_LITE_PROXY_MANAGED");
}

// 测试使用 Mutex 进行串行化，跨 await 持锁是预期行为
#[allow(clippy::await_holding_lock)]
#[tokio::test]
async fn foreign_claude_proxy_is_refused_before_backup_or_credential_sync() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    let provider = Provider::with_id(
        "claude-provider".to_string(),
        "Claude provider".to_string(),
        json!({
            "env": {
                "ANTHROPIC_BASE_URL": "https://provider.example",
                "ANTHROPIC_AUTH_TOKEN": "database-token"
            }
        }),
        None,
    );
    state
        .db
        .save_provider("claude", &provider)
        .expect("save provider");
    state
        .db
        .set_current_provider("claude", &provider.id)
        .expect("set current provider");

    let settings_path = get_claude_settings_path();
    std::fs::create_dir_all(settings_path.parent().expect("settings parent"))
        .expect("create Claude directory");
    let foreign_live = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "http://127.0.0.1:15721",
            "ANTHROPIC_AUTH_TOKEN": "foreign-token"
        }
    });
    std::fs::write(
        &settings_path,
        serde_json::to_vec_pretty(&foreign_live).expect("serialize foreign settings"),
    )
    .expect("write foreign Claude settings");

    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("reserve test port");
    let port = listener.local_addr().expect("read test port").port();
    drop(listener);
    let mut proxy_config = state.db.get_proxy_config().await.expect("get proxy config");
    proxy_config.listen_address = "127.0.0.1".to_string();
    proxy_config.listen_port = port;
    state
        .db
        .update_proxy_config(proxy_config)
        .await
        .expect("configure proxy");

    let error = state
        .proxy_service
        .set_takeover_for_app("claude", true)
        .await
        .expect_err("foreign proxy ownership should be refused");
    let unchanged_live: serde_json::Value =
        k_switch_lib::read_json_file(&settings_path).expect("read foreign settings");
    let unchanged_provider = state
        .db
        .get_provider_by_id(&provider.id, "claude")
        .expect("read provider")
        .expect("provider exists");
    let backup = state
        .db
        .get_live_backup("claude")
        .await
        .expect("read backup");

    let _ = state.proxy_service.stop().await;
    let _ = state.db.delete_live_backup("claude").await;

    assert!(error.contains("本地代理") || error.contains("proxy"));
    assert_eq!(unchanged_live, foreign_live);
    assert!(backup.is_none());
    assert_eq!(
        unchanged_provider.settings_config["env"]["ANTHROPIC_AUTH_TOKEN"],
        "database-token"
    );
}

// 测试使用 Mutex 进行串行化，跨 await 持锁是预期行为
#[allow(clippy::await_holding_lock)]
#[tokio::test]
async fn takeover_status_distinguishes_owned_foreign_and_ordinary_claude_config() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    let settings_path = get_claude_settings_path();
    std::fs::create_dir_all(settings_path.parent().expect("settings parent"))
        .expect("create Claude directory");

    let write_live = |base_url: &str, token: &str| {
        std::fs::write(
            &settings_path,
            serde_json::to_vec_pretty(&json!({
                "env": {
                    "ANTHROPIC_BASE_URL": base_url,
                    "ANTHROPIC_AUTH_TOKEN": token
                }
            }))
            .expect("serialize Claude settings"),
        )
        .expect("write Claude settings");
    };
    write_live("http://127.0.0.1:15731", "CC_SWITCH_LITE_PROXY_MANAGED");
    assert_eq!(
        claude_ownership(
            state
                .proxy_service
                .get_takeover_status()
                .await
                .expect("read Lite ownership"),
        )
        .as_deref(),
        Some("owned")
    );

    let custom_port = 28463;
    let mut proxy_config = state.db.get_proxy_config().await.expect("get proxy config");
    proxy_config.listen_port = custom_port;
    state
        .db
        .update_proxy_config(proxy_config)
        .await
        .expect("configure custom port");
    write_live(
        &format!("http://127.0.0.1:{custom_port}"),
        "CC_SWITCH_LITE_PROXY_MANAGED",
    );
    assert_eq!(
        claude_ownership(
            state
                .proxy_service
                .get_takeover_status()
                .await
                .expect("read custom ownership"),
        )
        .as_deref(),
        Some("owned")
    );

    write_live("http://127.0.0.1:15721", "PROXY_MANAGED");
    assert_eq!(
        claude_ownership(
            state
                .proxy_service
                .get_takeover_status()
                .await
                .expect("read foreign ownership"),
        )
        .as_deref(),
        Some("foreign")
    );

    write_live("https://provider.example", "ordinary-token");
    assert_eq!(
        claude_ownership(
            state
                .proxy_service
                .get_takeover_status()
                .await
                .expect("read ordinary ownership"),
        )
        .as_deref(),
        Some("none")
    );
}

// 测试使用 Mutex 进行串行化，跨 await 持锁是预期行为
#[allow(clippy::await_holding_lock)]
#[tokio::test]
async fn disabling_after_lost_ownership_keeps_live_config_and_deletes_sensitive_backup() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    let settings_path = get_claude_settings_path();
    std::fs::create_dir_all(settings_path.parent().expect("settings parent"))
        .expect("create Claude directory");
    let foreign_live = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "http://127.0.0.1:15721",
            "ANTHROPIC_AUTH_TOKEN": "foreign-owner-token"
        },
        "permissions": { "allow": ["Read"] }
    });
    std::fs::write(
        &settings_path,
        serde_json::to_vec_pretty(&foreign_live).expect("serialize foreign settings"),
    )
    .expect("write foreign settings");

    state
        .db
        .save_live_backup(
            "claude",
            &serde_json::to_string(&json!({
                "env": {
                    "ANTHROPIC_BASE_URL": "https://restore.example",
                    "ANTHROPIC_AUTH_TOKEN": "sensitive-restore-token"
                }
            }))
            .expect("serialize backup"),
        )
        .await
        .expect("save backup");
    let mut app_config = state
        .db
        .get_proxy_config_for_app("claude")
        .await
        .expect("get app proxy config");
    app_config.enabled = true;
    state
        .db
        .update_proxy_config_for_app(app_config)
        .await
        .expect("mark takeover enabled");

    state
        .proxy_service
        .set_takeover_for_app("claude", false)
        .await
        .expect("disable after ownership loss");

    let live: serde_json::Value =
        k_switch_lib::read_json_file(&settings_path).expect("read current settings");
    assert_eq!(live, foreign_live);
    assert!(state
        .db
        .get_live_backup("claude")
        .await
        .expect("read backup")
        .is_none());
    assert!(
        !state
            .db
            .get_proxy_config_for_app("claude")
            .await
            .expect("read app proxy config")
            .enabled
    );
}

// 测试使用 Mutex 进行串行化，跨 await 持锁是预期行为
#[allow(clippy::await_holding_lock)]
#[tokio::test]
async fn takeover_bind_failure_happens_before_harness_or_provider_changes() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    let provider = Provider::with_id(
        "claude-provider".to_string(),
        "Claude provider".to_string(),
        json!({
            "env": {
                "ANTHROPIC_BASE_URL": "https://provider.example",
                "ANTHROPIC_AUTH_TOKEN": "database-token"
            }
        }),
        None,
    );
    state
        .db
        .save_provider("claude", &provider)
        .expect("save provider");
    state
        .db
        .set_current_provider("claude", &provider.id)
        .expect("set current provider");

    let settings_path = get_claude_settings_path();
    std::fs::create_dir_all(settings_path.parent().expect("settings parent"))
        .expect("create Claude directory");
    let original_live = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "https://live.example",
            "ANTHROPIC_AUTH_TOKEN": "live-token"
        }
    });
    std::fs::write(
        &settings_path,
        serde_json::to_vec_pretty(&original_live).expect("serialize live settings"),
    )
    .expect("write live settings");

    let occupied = TcpListener::bind(("127.0.0.1", 0)).expect("reserve occupied port");
    let port = occupied.local_addr().expect("read occupied port").port();
    let mut proxy_config = state.db.get_proxy_config().await.expect("get proxy config");
    proxy_config.listen_address = "127.0.0.1".to_string();
    proxy_config.listen_port = port;
    state
        .db
        .update_proxy_config(proxy_config)
        .await
        .expect("configure occupied port");

    let result = state.proxy_service.start_with_takeover().await;
    let live: serde_json::Value =
        k_switch_lib::read_json_file(&settings_path).expect("read live settings");
    let unchanged_provider = state
        .db
        .get_provider_by_id(&provider.id, "claude")
        .expect("read provider")
        .expect("provider exists");
    let backup = state
        .db
        .get_live_backup("claude")
        .await
        .expect("read backup");
    drop(occupied);

    let _ = state.proxy_service.stop().await;
    let _ = state.db.delete_all_live_backups().await;

    assert!(
        result.is_err(),
        "occupied port should reject takeover startup"
    );
    assert_eq!(live, original_live);
    assert!(backup.is_none());
    assert_eq!(
        unchanged_provider.settings_config["env"]["ANTHROPIC_AUTH_TOKEN"],
        "database-token"
    );
}

// 测试使用 Mutex 进行串行化，跨 await 持锁是预期行为
#[allow(clippy::await_holding_lock)]
#[tokio::test]
async fn crash_recovery_restores_owned_latest_backup_and_clears_takeover_state() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    let settings_path = get_claude_settings_path();
    std::fs::create_dir_all(settings_path.parent().expect("settings parent"))
        .expect("create Claude directory");
    let latest_restore = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "https://latest-provider.example",
            "ANTHROPIC_AUTH_TOKEN": "latest-provider-token"
        },
        "permissions": { "allow": ["Read", "Bash"] }
    });
    state
        .db
        .save_live_backup(
            "claude",
            &serde_json::to_string(&latest_restore).expect("serialize latest backup"),
        )
        .await
        .expect("save latest backup");
    let owned_live = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "http://127.0.0.1:15731",
            "ANTHROPIC_AUTH_TOKEN": "CC_SWITCH_LITE_PROXY_MANAGED"
        }
    });
    std::fs::write(
        &settings_path,
        serde_json::to_vec_pretty(&owned_live).expect("serialize owned settings"),
    )
    .expect("write owned settings");
    let mut app_config = state
        .db
        .get_proxy_config_for_app("claude")
        .await
        .expect("get app proxy config");
    app_config.enabled = true;
    state
        .db
        .update_proxy_config_for_app(app_config)
        .await
        .expect("mark takeover enabled");

    state
        .proxy_service
        .recover_from_crash()
        .await
        .expect("recover owned takeover");

    let live: serde_json::Value =
        k_switch_lib::read_json_file(&settings_path).expect("read restored settings");
    assert_eq!(live, latest_restore);
    assert!(state
        .db
        .get_live_backup("claude")
        .await
        .expect("read backup")
        .is_none());
    assert!(
        !state
            .db
            .get_proxy_config_for_app("claude")
            .await
            .expect("read app proxy config")
            .enabled
    );
}

// 测试使用 Mutex 进行串行化，跨 await 持锁是预期行为
#[allow(clippy::await_holding_lock)]
#[tokio::test]
async fn codex_and_gemini_takeover_write_lite_marker_and_exact_urls() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    let codex_provider = Provider::with_id(
        "codex-provider".to_string(),
        "Codex provider".to_string(),
        json!({
            "auth": { "OPENAI_API_KEY": "codex-token" },
            "config": "model_provider = \"custom\"\nmodel = \"gpt-test\"\n\n[model_providers.custom]\nbase_url = \"https://codex.example/v1\"\nwire_api = \"responses\"\nrequires_openai_auth = true\n"
        }),
        None,
    );
    let gemini_provider = Provider::with_id(
        "gemini-provider".to_string(),
        "Gemini provider".to_string(),
        json!({
            "env": {
                "GEMINI_API_KEY": "gemini-token",
                "GOOGLE_GEMINI_BASE_URL": "https://gemini.example"
            }
        }),
        None,
    );
    for (app_type, provider) in [("codex", &codex_provider), ("gemini", &gemini_provider)] {
        state
            .db
            .save_provider(app_type, provider)
            .expect("save provider");
        state
            .db
            .set_current_provider(app_type, &provider.id)
            .expect("set current provider");
    }

    let codex_auth_path = get_codex_auth_path();
    let codex_config_path = get_codex_config_path();
    std::fs::create_dir_all(codex_auth_path.parent().expect("Codex parent"))
        .expect("create Codex directory");
    std::fs::write(
        &codex_auth_path,
        serde_json::to_vec_pretty(&codex_provider.settings_config["auth"])
            .expect("serialize Codex auth"),
    )
    .expect("write Codex auth");
    std::fs::write(
        &codex_config_path,
        codex_provider.settings_config["config"]
            .as_str()
            .expect("Codex config"),
    )
    .expect("write Codex config");

    let gemini_env_path = home.join(".gemini").join(".env");
    std::fs::create_dir_all(gemini_env_path.parent().expect("Gemini parent"))
        .expect("create Gemini directory");
    std::fs::write(
        &gemini_env_path,
        "GEMINI_API_KEY=gemini-token\nGOOGLE_GEMINI_BASE_URL=https://gemini.example\n",
    )
    .expect("write Gemini env");

    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("reserve test port");
    let port = listener.local_addr().expect("read test port").port();
    drop(listener);
    let mut proxy_config = state.db.get_proxy_config().await.expect("get proxy config");
    proxy_config.listen_port = port;
    state
        .db
        .update_proxy_config(proxy_config)
        .await
        .expect("configure proxy");

    state
        .proxy_service
        .set_takeover_for_app("codex", true)
        .await
        .expect("enable Codex takeover");
    state
        .proxy_service
        .set_takeover_for_app("gemini", true)
        .await
        .expect("enable Gemini takeover");

    let codex_auth: serde_json::Value =
        k_switch_lib::read_json_file(&codex_auth_path).expect("read Codex auth");
    let codex_config = std::fs::read_to_string(&codex_config_path).expect("read Codex config");
    let codex_toml: toml::Value = toml::from_str(&codex_config).expect("parse Codex config");
    let gemini_env = std::fs::read_to_string(&gemini_env_path).expect("read Gemini env");

    state
        .proxy_service
        .set_takeover_for_app("codex", false)
        .await
        .expect("disable Codex takeover");
    state
        .proxy_service
        .set_takeover_for_app("gemini", false)
        .await
        .expect("disable Gemini takeover");

    assert_eq!(codex_auth["OPENAI_API_KEY"], "CC_SWITCH_LITE_PROXY_MANAGED");
    assert_eq!(
        codex_toml["model_providers"]["custom"]["base_url"]
            .as_str()
            .expect("Codex proxy URL"),
        format!("http://127.0.0.1:{port}/v1")
    );
    assert!(gemini_env.contains("GEMINI_API_KEY=CC_SWITCH_LITE_PROXY_MANAGED"));
    assert!(gemini_env.contains(&format!("GOOGLE_GEMINI_BASE_URL=http://127.0.0.1:{port}")));
}

// 测试使用 Mutex 进行串行化，跨 await 持锁是预期行为
#[allow(clippy::await_holding_lock)]
#[tokio::test]
async fn proxy_endpoint_update_does_not_reclaim_foreign_harness_config() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let state = create_test_state().expect("create test state");
    let old_listener = TcpListener::bind(("127.0.0.1", 0)).expect("reserve old port");
    let old_port = old_listener.local_addr().expect("read old port").port();
    drop(old_listener);
    let mut proxy_config = state.db.get_proxy_config().await.expect("get proxy config");
    proxy_config.listen_port = old_port;
    state
        .db
        .update_proxy_config(proxy_config)
        .await
        .expect("configure old port");
    state.proxy_service.start().await.expect("start proxy");

    let settings_path = get_claude_settings_path();
    std::fs::create_dir_all(settings_path.parent().expect("settings parent"))
        .expect("create Claude directory");
    let foreign_live = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "http://127.0.0.1:15721",
            "ANTHROPIC_AUTH_TOKEN": "foreign-token"
        }
    });
    std::fs::write(
        &settings_path,
        serde_json::to_vec_pretty(&foreign_live).expect("serialize foreign settings"),
    )
    .expect("write foreign settings");
    state
        .db
        .save_live_backup(
            "claude",
            &serde_json::to_string(&json!({
                "env": { "ANTHROPIC_AUTH_TOKEN": "sensitive-backup" }
            }))
            .expect("serialize backup"),
        )
        .await
        .expect("save backup");
    let mut app_config = state
        .db
        .get_proxy_config_for_app("claude")
        .await
        .expect("get app proxy config");
    app_config.enabled = true;
    state
        .db
        .update_proxy_config_for_app(app_config)
        .await
        .expect("mark takeover enabled");

    let new_listener = TcpListener::bind(("127.0.0.1", 0)).expect("reserve new port");
    let new_port = new_listener.local_addr().expect("read new port").port();
    drop(new_listener);
    let mut updated = state
        .proxy_service
        .get_config()
        .await
        .expect("get service config");
    updated.listen_port = new_port;
    state
        .proxy_service
        .update_config(&updated)
        .await
        .expect("update proxy endpoint");

    let live: serde_json::Value =
        k_switch_lib::read_json_file(&settings_path).expect("read current settings");
    let backup = state
        .db
        .get_live_backup("claude")
        .await
        .expect("read backup");
    let enabled = state
        .db
        .get_proxy_config_for_app("claude")
        .await
        .expect("read app proxy config")
        .enabled;
    let _ = state.proxy_service.stop().await;

    assert_eq!(live, foreign_live);
    assert!(backup.is_none());
    assert!(!enabled);
}
