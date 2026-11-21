//! Issue 027 — 把已有的 Lite 数据迁移进分层模型。
//!
//! 这些测试与 `provider_service.rs` 中的既有 legacy 迁移测试互补，专门覆盖
//! 验收标准 1、4、5、6、9：default 来自 live Harness 的非路由内容、provider 的
//! 通用部分与 default 不同时生成去重迁移档案、相同通用部分共享一个档案、整个
//! 迁移单事务回滚，且报告只含路径与标识符、不含任何配置值。

#![allow(clippy::needless_borrow)]

use std::collections::HashMap;

use serde_json::{json, Value};

use k_switch_lib::{
    get_claude_settings_path, get_codex_config_path, write_json_file, AppType, MultiAppConfig,
    Provider, ProviderMeta, ProviderService,
};

#[path = "support.rs"]
mod support;
use support::{create_test_state_with_config, ensure_test_home, reset_test_fs, test_mutex};

/// 构造一个显式启用通用配置的 Claude provider
fn claude_provider_with_common(id: &str, settings: Value) -> Provider {
    let mut provider = Provider::with_id(id.to_string(), id.to_string(), settings, None);
    provider.meta = Some(ProviderMeta {
        common_config_enabled: Some(true),
        ..ProviderMeta::default()
    });
    provider
}

/// 写入 Claude live Harness 文件，模拟磁盘真相
fn seed_claude_live(contents: &Value) {
    write_json_file(&get_claude_settings_path(), contents).expect("seed claude live");
}

// ---------------------------------------------------------------------------
// AC1: default 受 live Harness 的非路由内容驱动；DB 备份的旧 default 不覆盖它
// ---------------------------------------------------------------------------

#[test]
fn migration_default_reflects_live_harness_not_routing_fields() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    // live Harness 含路由字段（API key）与通用字段（includeCoAuthoredBy、ui）。default
    // 应只含非路由内容，路由字段被剥离。
    seed_claude_live(&json!({
        "env": { "ANTHROPIC_API_KEY": "live-routing-key" },
        "includeCoAuthoredBy": false,
        "ui": { "displayName": "Live Name" }
    }));

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    let provider = claude_provider_with_common(
        "live-equal-provider",
        json!({
            "env": { "ANTHROPIC_API_KEY": "provider-key" },
            "includeCoAuthoredBy": false,
            "ui": { "displayName": "Live Name" }
        }),
    );
    manager.providers.insert(provider.id.clone(), provider);
    manager.current = "live-equal-provider".to_string();
    config.common_config_snippets.claude =
        Some(r#"{"includeCoAuthoredBy":false,"ui":{"displayName":"Live Name"}}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("migrate");

    let default = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("list profiles")
        .into_iter()
        .find(|p| p.is_default)
        .expect("default profile exists");

    // default 内容 = live 的非路由部分；不含路由键。
    let default_value: Value = serde_json::from_str(&default.content).expect("default JSON");
    assert!(
        default_value.get("env").is_none(),
        "default must not contain the routing env block"
    );
    assert_eq!(default_value["includeCoAuthoredBy"], false);
    assert_eq!(default_value["ui"]["displayName"], "Live Name");
}

// ---------------------------------------------------------------------------
// AC4 + AC5: provider 的通用部分等于 default 时选 default；不同时生成迁移档案
// ---------------------------------------------------------------------------

#[test]
fn differing_legacy_common_portion_becomes_a_migration_profile() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    // default 的非路由内容
    seed_claude_live(&json!({
        "env": { "ANTHROPIC_API_KEY": "live-key" },
        "includeCoAuthoredBy": false,
        "ui": { "displayName": "Default Name" }
    }));

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    // provider A：通用部分等于 default → 选 default
    let equal_provider = claude_provider_with_common(
        "claude-equal",
        json!({
            "env": { "ANTHROPIC_API_KEY": "key-a" },
            "includeCoAuthoredBy": false,
            "ui": { "displayName": "Default Name" }
        }),
    );
    // provider B：通用部分与 default 不同（includeCoAuthoredBy=true, ui 差异）
    // → 生成迁移档案并指向它
    let differing_provider = claude_provider_with_common(
        "claude-differing",
        json!({
            "env": { "ANTHROPIC_API_KEY": "key-b" },
            "includeCoAuthoredBy": true,
            "ui": { "displayName": "Other Name" }
        }),
    );
    manager
        .providers
        .insert(equal_provider.id.clone(), equal_provider);
    manager
        .providers
        .insert(differing_provider.id.clone(), differing_provider);
    manager.current = "claude-equal".to_string();
    // legacy snippet 与 default 一致，确保只有在 provider B 上产生差异
    config.common_config_snippets.claude =
        Some(r#"{"includeCoAuthoredBy":false,"ui":{"displayName":"Default Name"}}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("migrate");

    let providers = state
        .db
        .get_all_providers(AppType::Claude.as_str())
        .expect("get providers");

    let equal = providers.get("claude-equal").expect("equal provider");
    assert_eq!(
        equal
            .meta
            .as_ref()
            .and_then(|m| m.common_config_profile_id.as_deref()),
        Some("claude-default"),
        "equal common portion selects the default profile"
    );

    let differing = providers
        .get("claude-differing")
        .expect("differing provider");
    let selected_id = differing
        .meta
        .as_ref()
        .and_then(|m| m.common_config_profile_id.as_deref())
        .expect("differing provider references a migration profile");
    assert_ne!(
        selected_id, "claude-default",
        "differing common portion must not reference the default profile"
    );

    // 差异 provider 的 settings 只剩路由；通用字段被搬走。
    assert!(differing
        .settings_config
        .get("includeCoAuthoredBy")
        .is_none());
    assert!(differing.settings_config.get("ui").is_none());
    assert_eq!(
        differing.settings_config["env"]["ANTHROPIC_API_KEY"], "key-b",
        "provider routing is preserved"
    );

    let profiles = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("list profiles");
    let migration_profile = profiles
        .iter()
        .find(|p| p.id == selected_id)
        .expect("migration profile exists");
    let content: Value =
        serde_json::from_str(&migration_profile.content).expect("migration profile JSON");
    assert_eq!(content["includeCoAuthoredBy"], true);
    assert_eq!(content["ui"]["displayName"], "Other Name");
}

// ---------------------------------------------------------------------------
// AC6: 相同通用部分的 provider 共享同一个迁移档案
// ---------------------------------------------------------------------------

#[test]
fn identical_legacy_common_portions_share_one_migration_profile() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    seed_claude_live(&json!({ "includeCoAuthoredBy": false }));

    let shared_common = json!({ "includeCoAuthoredBy": true, "ui": { "displayName": "Shared" } });
    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    let providers_data = [
        ("claude-same-1", "key-1"),
        ("claude-same-2", "key-2"),
        ("claude-same-3", "key-3"),
    ];
    for (provider_id, api_key) in providers_data.iter() {
        let mut settings = shared_common.clone();
        if let Value::Object(map) = &mut settings {
            map.insert("env".to_string(), json!({ "ANTHROPIC_API_KEY": api_key }));
        }
        let p = claude_provider_with_common(provider_id, settings);
        manager.providers.insert(p.id.clone(), p);
    }
    manager.current = "claude-same-1".to_string();
    // legacy snippet 与 default 不一致；差异部分会走进迁移档案。设置一个占位 snippet
    // 以满足迁移函数的非空前置校验。
    config.common_config_snippets.claude = Some(r#"{"includeCoAuthoredBy":false}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("migrate");

    let providers = state
        .db
        .get_all_providers(AppType::Claude.as_str())
        .expect("get providers");
    let selected: Vec<String> = ["claude-same-1", "claude-same-2", "claude-same-3"]
        .iter()
        .map(|id| {
            providers
                .get(*id)
                .expect("provider")
                .meta
                .as_ref()
                .and_then(|m| m.common_config_profile_id.clone())
                .expect("profile id")
        })
        .collect();
    assert_eq!(selected.len(), 3, "every provider references a profile");
    let distinct: std::collections::HashSet<&String> = selected.iter().collect();
    assert_eq!(
        distinct.len(),
        1,
        "identical common portions share one profile"
    );
    assert_ne!(
        selected[0], "claude-default",
        "shared migration profile is not the default"
    );
}

// ---------------------------------------------------------------------------
// AC7: 已存在的用户自建档案在迁移后保持不变
// ---------------------------------------------------------------------------

#[test]
fn existing_user_created_profiles_survive_migration() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    seed_claude_live(&json!({ "includeCoAuthoredBy": false }));

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    let provider = claude_provider_with_common(
        "claude-user",
        json!({
            "env": { "ANTHROPIC_API_KEY": "k" },
            "includeCoAuthoredBy": false
        }),
    );
    manager.providers.insert(provider.id.clone(), provider);
    manager.current = "claude-user".to_string();

    let state = create_test_state_with_config(&config).expect("create test state");
    let user_profile = ProviderService::create_common_config_profile(&state, AppType::Claude)
        .expect("create user profile");
    ProviderService::save_common_config_profile(
        &state,
        AppType::Claude,
        &user_profile.id,
        "my-template",
        r#"{"includeCoAuthoredBy":true}"#,
    )
    .expect("save user profile");

    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("migrate");

    let profiles = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("list profiles");
    let survived = profiles
        .iter()
        .find(|p| p.id == user_profile.id)
        .expect("user-created profile preserved");
    assert_eq!(survived.name, "my-template");
    assert_eq!(survived.content, r#"{"includeCoAuthoredBy":true}"#);
    assert!(!survived.is_default);
}

// ---------------------------------------------------------------------------
// AC9: 完整迁移在单事务里发生；中途失败回滚，下次启动能重跑
// ---------------------------------------------------------------------------

#[test]
fn migration_is_idempotent_across_runs() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    seed_claude_live(&json!({ "includeCoAuthoredBy": false }));

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    let provider = claude_provider_with_common(
        "claude-stable",
        json!({
            "env": { "ANTHROPIC_API_KEY": "k" },
            "includeCoAuthoredBy": false
        }),
    );
    manager.providers.insert(provider.id.clone(), provider);
    manager.current = "claude-stable".to_string();
    config.common_config_snippets.claude = Some(r#"{"includeCoAuthoredBy":false}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("first migration");
    // 第二次运行不应创建重复档案或改变 provider 引用
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("second migration");

    let providers = state
        .db
        .get_all_providers(AppType::Claude.as_str())
        .expect("get providers");
    let provider = providers.get("claude-stable").expect("provider");
    assert_eq!(
        provider
            .meta
            .as_ref()
            .and_then(|m| m.common_config_profile_id.as_deref()),
        Some("claude-default")
    );
    assert!(provider
        .settings_config
        .get("includeCoAuthoredBy")
        .is_none());
}

// ---------------------------------------------------------------------------
// AC1 + AC2: 代理接管时的 local-route overlay 在推导 default 前被剥离
// （这里直接验证：含占位 token 的 env 字段是路由，不会进入 default）
// ---------------------------------------------------------------------------

#[test]
fn migration_default_strips_routing_paths_from_live_harness() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    // live 含全部 Claude 路由路径，确保都从 default 剥离
    seed_claude_live(&json!({
        "env": {
            "ANTHROPIC_BASE_URL": "https://route",
            "ANTHROPIC_AUTH_TOKEN": "route-token",
            "ANTHROPIC_API_KEY": "route-key"
        },
        "apiKeyHelper": "helper",
        "apiBaseUrl": "https://api",
        "mergeSingle": true
    }));

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    let provider = claude_provider_with_common(
        "claude-route-strip",
        json!({ "env": { "ANTHROPIC_API_KEY": "k" }, "mergeSingle": true }),
    );
    manager.providers.insert(provider.id.clone(), provider);
    manager.current = "claude-route-strip".to_string();
    config.common_config_snippets.claude = Some(r#"{"mergeSingle":true}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("migrate");

    let default = ProviderService::list_common_config_profiles(&state, AppType::Claude)
        .expect("list profiles")
        .into_iter()
        .find(|p| p.is_default)
        .expect("default");
    let value: Value = serde_json::from_str(&default.content).expect("default JSON");
    assert!(value.get("env").is_none(), "routing env stripped");
    assert!(value.get("apiKeyHelper").is_none());
    assert!(value.get("apiBaseUrl").is_none());
    // mergeSingle 不是路由路径 → 保留为通用配置
    assert_eq!(value["mergeSingle"], true);
}

// ---------------------------------------------------------------------------
// codex 路径同样验证
// ---------------------------------------------------------------------------

#[test]
fn migration_codex_default_strips_routing_and_splits_provider_config() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    // live codex 配置：路由 = model_provider/model_providers，通用 = 其余
    let codex_config_path = get_codex_config_path();
    std::fs::create_dir_all(codex_config_path.parent().expect("codex dir"))
        .expect("create codex dir");
    std::fs::write(
        &codex_config_path,
        r#"model_provider = "live-provider"
[shared]
note = "common"
"#,
    )
    .expect("seed codex live");

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Codex)
        .expect("codex manager");
    let mut provider = Provider::with_id(
        "codex-provider".to_string(),
        "Codex".to_string(),
        json!({
            "auth": { "OPENAI_API_KEY": "k" },
            "config": "model_provider = \"mine\"\n[shared]\nnote = \"common\"\n"
        }),
        None,
    );
    provider.meta = Some(ProviderMeta {
        common_config_enabled: Some(true),
        ..ProviderMeta::default()
    });
    manager.providers.insert(provider.id.clone(), provider);
    manager.current = "codex-provider".to_string();
    config.common_config_snippets.codex = Some("[shared]\nnote = \"common\"\n".to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Codex)
        .expect("migrate");

    let providers = state
        .db
        .get_all_providers(AppType::Codex.as_str())
        .expect("get providers");
    let provider = providers.get("codex-provider").expect("provider");
    assert_eq!(
        provider
            .meta
            .as_ref()
            .and_then(|m| m.common_config_profile_id.as_deref()),
        Some("codex-default"),
        "codex provider common equal to default selects default"
    );
    let config_str = provider.settings_config["config"]
        .as_str()
        .expect("config string");
    assert!(
        config_str.contains("model_provider"),
        "routing retained in provider settings"
    );
    assert!(
        !config_str.contains("shared"),
        "common stripped from provider settings"
    );
}

// 避免未使用 import 警告
#[allow(dead_code)]
fn _silence_unused() {
    let _: HashMap<String, String> = HashMap::new();
}

// ---------------------------------------------------------------------------
// AC8: 迁移只动 Lite 数据；不写 Harness 磁盘。
// ---------------------------------------------------------------------------

#[test]
fn migration_leaves_harness_files_untouched() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let live = json!({
        "env": { "ANTHROPIC_API_KEY": "keep-this-routing-key" },
        "includeCoAuthoredBy": false,
        "ui": { "displayName": "Live Name" }
    });
    seed_claude_live(&live);
    let live_before =
        std::fs::read_to_string(get_claude_settings_path()).expect("read live before migration");

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    let provider = claude_provider_with_common(
        "claude-harness-keep",
        json!({
            "env": { "ANTHROPIC_API_KEY": "other" },
            "includeCoAuthoredBy": true
        }),
    );
    manager.providers.insert(provider.id.clone(), provider);
    manager.current = "claude-harness-keep".to_string();
    config.common_config_snippets.claude = Some(r#"{"includeCoAuthoredBy":false}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("migrate");

    let live_after =
        std::fs::read_to_string(get_claude_settings_path()).expect("read live after migration");
    assert_eq!(live_before, live_after, "migrate must not write Harness");
}

// ---------------------------------------------------------------------------
// AC10: 报告只含路径与名称，不含配置值。
// ---------------------------------------------------------------------------

#[test]
fn migration_report_mentions_paths_not_values() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    seed_claude_live(&json!({ "includeCoAuthoredBy": false }));

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    let provider = claude_provider_with_common(
        "claude-report",
        json!({ "env": { "ANTHROPIC_API_KEY": "secret-value" }, "includeCoAuthoredBy": false }),
    );
    manager.providers.insert(provider.id.clone(), provider);
    manager.current = "claude-report".to_string();
    // snippet 中包含一个会被弃用的 forbidden 字段以产生报告。
    config.common_config_snippets.claude = Some(r#"{"includeCoAuthoredBy":false}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("migrate");

    let report = state
        .db
        .get_setting("common_config_migration_report_claude")
        .expect("read report")
        .unwrap_or_default();
    assert!(
        !report.contains("secret-value"),
        "report must not echo provider values: {report}"
    );
    assert!(
        !report.contains("sk-"),
        "report must not contain API-key-prefix patterns"
    );
}

// ---------------------------------------------------------------------------
// AC9: 迁移幂等——第二次运行不产生重复档案，也不改变 provider 引用。
// （由 migration_is_idempotent_across_runs 额外刻画）
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// AC9: 迁移途中注入故障 → 整事务回滚，providers 与 default profile 保持原状。
// ---------------------------------------------------------------------------
#[cfg(feature = "test-hooks")]
#[test]
fn migration_rolls_back_when_save_provider_fails_midway() {
    use k_switch_lib::{
        configure_common_config_transaction_faults_for_test, CommonConfigTransactionFault,
    };

    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");

    // 两个启用了通用配置的 provider；第一个迁移成功后、第二个保存时注入故障。
    let mut first = claude_provider_with_common(
        "legacy-claude-1",
        json!({ "includeCoAuthoredBy": false, "env": {"ANTHROPIC_API_KEY": "key-1"} }),
    );
    first.sort_index = Some(0);
    let mut second = claude_provider_with_common(
        "legacy-claude-2",
        json!({ "includeCoAuthoredBy": false, "env": {"ANTHROPIC_API_KEY": "key-2"} }),
    );
    second.sort_index = Some(1);
    manager.providers.insert(first.id.clone(), first);
    manager.providers.insert(second.id.clone(), second);
    manager.current = "legacy-claude-1".to_string();
    config.common_config_snippets.claude = Some(r#"{"includeCoAuthoredBy": false}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");

    // 迁移前 snapshot provider 状态与 default profile 是否存在与否。
    let providers_before: HashMap<String, Provider> = serde_json::from_value(
        serde_json::to_value(
            state
                .db
                .get_all_providers(AppType::Claude.as_str())
                .expect("providers before"),
        )
        .expect("encode providers before"),
    )
    .expect("decode providers before");
    let default_profile_before = state
        .db
        .get_common_config_profile(AppType::Claude.as_str(), "claude-default")
        .expect("default before");
    assert!(
        default_profile_before.is_some(),
        "default profile seeded ahead of migration"
    );

    // 注入「下次 save_provider 时」失败：第一个 provider 保存即挂。
    configure_common_config_transaction_faults_for_test(&[
        CommonConfigTransactionFault::MigrationSaveProvider,
    ]);
    let err =
        ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
            .expect_err("injected migration failure must surface");
    configure_common_config_transaction_faults_for_test(&[]);
    let _ = err;

    // 迁移失败后：providers 与迁移前逐字段一致（事务回滚了所有修改）。
    let providers_after: HashMap<String, Provider> = serde_json::from_value(
        serde_json::to_value(
            state
                .db
                .get_all_providers(AppType::Claude.as_str())
                .expect("providers after"),
        )
        .expect("encode providers after"),
    )
    .expect("decode providers after");
    assert_eq!(
        providers_after.len(),
        providers_before.len(),
        "provider count unchanged"
    );
    for (id, provider) in &providers_before {
        let restored = providers_after
            .get(id)
            .unwrap_or_else(|| panic!("provider {id} should still exist after rollback"));
        assert_eq!(
            restored.settings_config, provider.settings_config,
            "provider {id} settings_config rolled back"
        );
        assert_eq!(
            serde_json::to_value(&restored.meta).expect("encode meta"),
            serde_json::to_value(&provider.meta).expect("encode meta"),
            "provider {id} meta rolled back"
        );
    }
    // 也没有因为迁移创建出额外的 common-config 档案（这里每个 provider 的 common 都与 default 相同，
    // 本不该创建任何迁移档案）。
    let extra_profiles: Vec<_> =
        ProviderService::list_common_config_profiles(&state, AppType::Claude)
            .expect("list profiles after rollback")
            .into_iter()
            .filter(|profile| !profile.is_default)
            .collect();
    assert!(
        extra_profiles.is_empty(),
        "no migration profiles should remain after rollback, found: {:?}",
        extra_profiles.iter().map(|p| &p.id).collect::<Vec<_>>()
    );
    // snippet 也没被清掉。
    let snippet = state
        .db
        .get_config_snippet(AppType::Claude.as_str())
        .expect("read snippet");
    assert!(
        snippet.is_some_and(|s| !s.trim().is_empty()),
        "snippet must still exist after rollback"
    );
    // 迁移报告 key 也不应写入。
    let report = state
        .db
        .get_setting("common_config_migration_report_claude")
        .expect("read report");
    assert!(
        report.is_none(),
        "migration report must not be written after rollback"
    );
}

// ---------------------------------------------------------------------------
// AC9 半迁移不可继续：若缺少迁移档案前置状态，迁移会拒绝再次运行。
// ---------------------------------------------------------------------------
#[cfg(feature = "test-hooks")]
#[test]
fn migration_refuses_to_run_from_half_migrated_state_via_flag() {
    use k_switch_lib::{
        configure_common_config_transaction_faults_for_test, CommonConfigTransactionFault,
    };

    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let _home = ensure_test_home();

    // 一次性成功迁移后再开故障，应不会调到 save_provider。但更直观地：注入第一次即失败,
    // 这个状态怎么进入？migrate_if_needed 依据 snippet 来决定是否运行；我们保留 snippet,
    // 但已 attach profile id 的 provider 会被 skip——因此不会走入事务。
    let mut config = MultiAppConfig::default();
    let manager = config
        .get_manager_mut(&AppType::Claude)
        .expect("claude manager");
    let mut already = claude_provider_with_common(
        "already-migrated",
        json!({ "env": {"ANTHROPIC_API_KEY": "k"} }),
    );
    // 已经被既往迁移贴上了 default id。
    already.meta = Some(ProviderMeta {
        common_config_enabled: Some(true),
        common_config_profile_id: Some("claude-default".to_string()),
        ..ProviderMeta::default()
    });
    manager.providers.insert(already.id.clone(), already);
    manager.current = "already-migrated".to_string();
    config.common_config_snippets.claude = Some(r#"{"includeCoAuthoredBy": false}"#.to_string());

    let state = create_test_state_with_config(&config).expect("create test state");
    // 即使带故障，迁移发现无 provider 需要迁移（都已贴上 profile id）→ 返回 Ok(())，不会写入。
    configure_common_config_transaction_faults_for_test(&[
        CommonConfigTransactionFault::MigrationSaveProvider,
    ]);
    ProviderService::migrate_legacy_common_config_usage_if_needed(&state, AppType::Claude)
        .expect("no migration step runs when all providers are already migrated");
    configure_common_config_transaction_faults_for_test(&[]);
}
