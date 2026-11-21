use k_switch_lib::{effective_files, read_live_common_config, AppType, ConfigSource};
use serde_json::json;

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

#[test]
fn claude_effective_file_renders_canonical_settings_json_with_secrets_masked() {
    let routing = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "https://api.example.com",
            "ANTHROPIC_AUTH_TOKEN": "sk-secret-token"
        }
    });
    let common = json!({ "env": { "ENABLE_TOOL_SEARCH": "true" } });

    let files = effective_files(&AppType::Claude, &routing, &common, None);

    assert_eq!(files.len(), 1);
    let file = &files[0];
    assert_eq!(file.label, "settings.json");
    assert_eq!(file.language, "json");
    assert!(!file.missing);

    // The merged canonical JSON contains the route and common fields.
    assert!(file.content.contains("ANTHROPIC_BASE_URL"));
    assert!(file.content.contains("https://api.example.com"));
    assert!(file.content.contains("ENABLE_TOOL_SEARCH"));
    assert!(file.content.contains("true"));
    // The secret token is masked and never appears verbatim.
    assert!(!file.content.contains("sk-secret-token"));
    assert!(file.content.contains("***"));
}

#[test]
fn claude_effective_file_provenance_colors_value_and_structural_lines_neutrally() {
    let routing = json!({
        "env": { "ANTHROPIC_BASE_URL": "https://api.example.com" }
    });
    let common = json!({ "includeCoAuthoredBy": false });

    let files = effective_files(&AppType::Claude, &routing, &common, None);
    let file = &files[0];

    // One source line per rendered content line.
    assert_eq!(file.lines.len(), file.content.lines().count());

    // At least one routing-coloured line and one common-coloured line exist.
    assert!(file
        .lines
        .iter()
        .any(|l| l.source == Some(ConfigSource::Routing)));
    assert!(file
        .lines
        .iter()
        .any(|l| l.source == Some(ConfigSource::Common)));
    // Structural lines (braces, blank, etc.) stay neutral.
    assert!(file.lines.iter().any(|l| l.source.is_none()));
}

#[test]
fn codex_effective_files_split_into_config_toml_and_masked_auth_json() {
    let routing = json!({
        "model_provider": "custom",
        "model_providers": { "custom": { "base_url": "https://api.example.com/v1" } }
    });
    let common = json!({ "model": "gpt-5.6-sol" });

    let files = effective_files(&AppType::Codex, &routing, &common, None);

    // 046: Codex 有效配置只含 config.toml,不再重复 auth.json
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].label, "config.toml");
    assert_eq!(files[0].language, "toml");
    assert!(!files[0].missing);
    assert!(files[0].content.contains("model_provider"));
    assert!(files[0].content.contains("gpt-5.6-sol"));
    assert!(files.iter().all(|f| f.label != "auth.json"));
}

#[test]
fn gemini_effective_files_split_into_env_and_settings_json() {
    let routing = json!({
        "env": { "GEMINI_API_KEY": "sk-gemini-secret", "GOOGLE_GEMINI_BASE_URL": "https://api.example.com" }
    });
    let common = json!({
        "env": { "ENABLE_TOOL_SEARCH": "true" },
        "config": { "telemetry": { "enabled": false } }
    });

    let files = effective_files(&AppType::Gemini, &routing, &common, None);

    assert_eq!(files.len(), 2);
    assert_eq!(files[0].label, ".env");
    assert_eq!(files[0].language, "env");
    assert!(!files[0].missing);
    assert!(files[0].content.contains("GOOGLE_GEMINI_BASE_URL"));
    assert!(files[0].content.contains("https://api.example.com"));
    assert!(!files[0].content.contains("sk-gemini-secret"));
    assert!(files[0].content.contains("***"));

    assert_eq!(files[1].label, "settings.json");
    assert_eq!(files[1].language, "json");
    assert!(files[1].content.contains("telemetry"));
}

#[test]
fn codex_effective_config_preserves_toml_field_ordering() {
    // 路由在前、表随后、通用最后：与写入事务一致
    let routing = json!({
        "model_provider": "custom",
        "model_providers": {
            "custom": {
                "base_url": "https://anyrouter.top/v1",
                "experimental_bearer_token": "sk-rt",
                "request_max_retries": 6
            }
        }
    });
    let common = json!({
        "approval": { "approval_policy": "never" },
        "model": "gpt-5.6-sol"
    });

    let files = effective_files(&AppType::Codex, &routing, &common, None);
    let toml_file = files
        .iter()
        .find(|f| f.label == "config.toml")
        .expect("config.toml");
    let content = &toml_file.content;

    // TOML 语法要求标量在表之前：从合并顺序看（routing 先、common 补缺），
    // 标量序应为 model_provider(routing) < model(common)。
    let model_provider_idx = content.find("model_provider =").expect("model_provider");
    let common_model_idx = content.find("model = ").expect("common model");
    assert!(
        model_provider_idx < common_model_idx,
        "routing scalar 应在 common scalar 之前"
    );

    // 表类键按插入顺序：routing 表 model_providers 先插入，common 表 approval 后补。
    // toml_edit 会把顶层所有表放在标量后，保持各自的相对顺序。
    let model_providers_idx = content
        .find("[model_providers")
        .expect("model_providers table");
    let common_approval_idx = content.find("[approval]").expect("approval table");
    assert!(
        model_providers_idx < common_approval_idx,
        "routing 表应在 common 表之前"
    );
}

#[test]
fn codex_effective_config_read_write_roundtrip_preserves_order() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let codex_dir = home.join(".codex");
    std::fs::create_dir_all(&codex_dir).expect("create codex dir");
    // 磁盘原序：model_provider, model, [approval], [model_providers.custom]
    std::fs::write(
        codex_dir.join("config.toml"),
        concat!(
            "model_provider = \"custom\"\n",
            "model = \"gpt-5.6-sol\"\n",
            "\n[approval]\n",
            "approval_policy = \"never\"\n",
            "\n[model_providers.custom]\n",
            "base_url = \"https://anyrouter.top/v1\"\n",
        ),
    )
    .expect("write config");

    let live = k_switch_lib::read_live_config(&AppType::Codex).expect("read live config");
    // 读盘保序：gatekeeper 检查 top-level 键的相对顺序与磁盘一致
    let keys: Vec<String> = live
        .as_object()
        .expect("live config is object")
        .keys()
        .cloned()
        .collect();
    let mp = keys
        .iter()
        .position(|k| k == "model_provider")
        .expect("model_provider key");
    let m = keys.iter().position(|k| k == "model").expect("model key");
    let approval = keys
        .iter()
        .position(|k| k == "approval")
        .expect("approval key");
    let mps = keys
        .iter()
        .position(|k| k == "model_providers")
        .expect("model_providers key");
    assert!(
        mp < m && m < approval && approval < mps,
        "读盘序列应与磁盘行序一致"
    );

    // render back：写盘恢复出来的文本依旧按读到的顺序走
    let common = read_live_common_config(&AppType::Codex).expect("read common");
    let text = k_switch_lib::render_config_text(&AppType::Codex, &common).expect("render common");
    let common_model_idx = text.find("model = ").expect("model in rendered");
    let common_approval_idx = text.find("[approval]").expect("approval in rendered");
    assert!(
        common_model_idx < common_approval_idx,
        "model 应排在 [approval] 之前"
    );
}

#[test]
fn codex_effective_config_config_toml_lines_carry_provenance() {
    let routing = json!({
        "model_provider": "custom",
        "model_providers": {
            "custom": { "base_url": "https://anyrouter.top/v1" }
        }
    });
    let common = json!({ "model": "gpt-5.6-sol" });

    let files = effective_files(&AppType::Codex, &routing, &common, None);
    let toml_file = files
        .iter()
        .find(|f| f.label == "config.toml")
        .expect("config.toml");
    assert!(!toml_file.lines.is_empty());
    assert_eq!(
        toml_file.lines.len(),
        toml_file.content.lines().count(),
        "每行都应匹配一个 source 记录"
    );

    let counts = toml_file
        .lines
        .iter()
        .fold((0, 0, 0), |(r, c, n), line| match line.source {
            Some(ConfigSource::Routing) => (r + 1, c, n),
            Some(ConfigSource::Common) => (r, c + 1, n),
            _ => (r, c, n + 1),
        });
    assert!(counts.0 > 0, "should have routing-colored lines");
    assert!(counts.1 > 0, "should have common-colored lines");
}

#[test]
fn codex_effective_config_overlay_lines_are_colored_yellow() {
    let routing = json!({
        "model_provider": "custom",
        "model_providers": { "custom": { "base_url": "https://anyrouter.top/v1" } }
    });
    let common = json!({ "model": "gpt-5.6-sol" });
    let overlay = json!({
        "model_provider": "cc-switch-proxy"
    });

    let files = effective_files(&AppType::Codex, &routing, &common, Some(&overlay));
    let toml_file = files
        .iter()
        .find(|f| f.label == "config.toml")
        .expect("config.toml");

    let model_provider_line = toml_file
        .content
        .lines()
        .position(|line| line.contains("model_provider"))
        .expect("model_provider line");
    assert_eq!(
        toml_file.lines[model_provider_line].source,
        Some(ConfigSource::LocalRouteOverlay),
        "model_provider 应被标为 LocalRouteOverlay"
    );
}

#[test]
fn codex_effective_config_keeps_table_order_equal_to_compose_order() {
    // codex 有效配置：routing 键先于 common 键（与写入事务一致）
    let routing = json!({
        "model_provider": "custom",
        "model_providers": { "custom": { "base_url": "https://anyrouter.top/v1" } }
    });
    let common = json!({
        "approval": { "approval_policy": "never" },
        "model": "gpt-5.6-sol"
    });

    let files = effective_files(&AppType::Codex, &routing, &common, None);
    let toml_file = files
        .iter()
        .find(|f| f.label == "config.toml")
        .expect("config.toml");
    let content = &toml_file.content;

    let model_provider_idx = content.find("model_provider =").expect("model_provider");
    let common_model_idx = content.find("model = ").expect("model");
    let model_providers_idx = content.find("[model_providers").expect("model_providers");
    let common_approval_idx = content.find("[approval]").expect("approval");

    assert!(
        model_provider_idx < common_model_idx,
        "routing 标量先于 common 标量"
    );
    assert!(
        model_providers_idx < common_approval_idx,
        "routing 表先于 common 表"
    );
    assert!(common_model_idx < model_providers_idx, "标量整体上在表之前");
}

#[test]
fn codex_effective_config_effective_preserve_order_through_full_roundtrip() {
    // 读盘 -> split -> render_config_text -> compose -> render,
    // 每一步都要保序：读盘恢复出的 top-level 顺序应与磁盘原文一致。
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let codex_dir = home.join(".codex");
    std::fs::create_dir_all(&codex_dir).expect("create codex dir");
    // 顶层标量必须先于所有表头，否则会被解析进前面的表。
    // 这里的磁盘原序：model_provider、model 两个标量挪前，之后两表。[features] 在前、[model_providers] 在后。
    std::fs::write(
        codex_dir.join("config.toml"),
        concat!(
            "model_provider = \"custom\"\n",
            "model = \"gpt-5.6-sol\"\n",
            "\n[approval]\n",
            "approval_policy = \"never\"\n",
            "\n[features]\n",
            "some_flag = true\n",
            "\n[model_providers.custom]\n",
            "base_url = \"https://anyrouter.top/v1\"\n",
        ),
    )
    .expect("write config");

    let live = k_switch_lib::read_live_config(&AppType::Codex).expect("read live config");
    let keys: Vec<String> = live.as_object().expect("object").keys().cloned().collect();
    // 磁盘原序： model_provider, model, [approval], [features], [model_providers]
    let mp = keys
        .iter()
        .position(|k| k == "model_provider")
        .expect("model_provider");
    let model = keys.iter().position(|k| k == "model").expect("model");
    let approval = keys.iter().position(|k| k == "approval").expect("approval");
    let features = keys.iter().position(|k| k == "features").expect("features");
    let mps = keys
        .iter()
        .position(|k| k == "model_providers")
        .expect("model_providers");
    assert!(
        mp < model && model < approval && approval < features && features < mps,
        "读盘键序需与磁盘行序一致"
    );

    let common = k_switch_lib::read_live_common_config(&AppType::Codex).expect("common");
    let rendered_common =
        k_switch_lib::render_config_text(&AppType::Codex, &common).expect("render common");
    // 通用面板只应包含 common 键；routing 键(model_provider、model_providers)全被剥离
    assert!(!rendered_common.contains("model_provider"));
    assert!(rendered_common.contains("model = \"gpt-5.6-sol\""));
    assert!(rendered_common.contains("[approval]"));
    assert!(rendered_common.contains("[features]"));
    assert!(!rendered_common.contains("[model_providers"));
}
