use std::fs;
use std::sync::Arc;

use k_switch_lib::{apply_profile_to_disk, list_profiles_with_live_default, AppType, Database};

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

fn db() -> Arc<Database> {
    Arc::new(Database::init().expect("init test database"))
}

fn write_codex_config(home: &std::path::Path, body: &str) {
    let dir = home.join(".codex");
    fs::create_dir_all(&dir).expect("create codex dir");
    fs::write(dir.join("config.toml"), body).expect("write codex config");
}

fn read_codex_config(home: &std::path::Path) -> String {
    fs::read_to_string(home.join(".codex").join("config.toml")).expect("read codex config")
}

/// 由当前磁盘 default 内容造一个自建档案（复制即冻结，此后不随磁盘变化）。
/// 取代已删除的 copy_default_to_new_profile 服务函数。
fn snapshot_default_as_new_profile(
    database: &Arc<Database>,
    app: &AppType,
    name: &str,
) -> k_switch_lib::CommonConfigProfile {
    let live = k_switch_lib::read_live_common_config(app).expect("read live common");
    let content = k_switch_lib::render_config_text(app, &live).expect("render");
    let created = database
        .create_common_config_profile(app.as_str(), &content)
        .expect("create profile");
    database
        .update_common_config_profile(app.as_str(), &created.id, name, &content)
        .expect("name profile")
}

#[test]
fn the_default_profile_content_comes_from_disk_not_from_the_database() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_codex_config(home, "model_provider = \"custom\"\nmodel = \"from-disk\"\n");

    let database = db();
    let profiles = list_profiles_with_live_default(&database, &AppType::Codex)
        .expect("list profiles with live default");
    let default = profiles
        .iter()
        .find(|profile| profile.is_default)
        .expect("default profile present");

    assert!(default.content.contains("from-disk"));
    // 路由字段不属于通用配置
    assert!(!default.content.contains("model_provider"));
}

#[test]
fn the_default_profile_follows_later_disk_changes() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_codex_config(home, "model = \"first\"\n");
    let database = db();

    let before = list_profiles_with_live_default(&database, &AppType::Codex).expect("list first");
    assert!(before
        .iter()
        .find(|p| p.is_default)
        .expect("default")
        .content
        .contains("first"));

    write_codex_config(home, "model = \"second\"\n");

    let after = list_profiles_with_live_default(&database, &AppType::Codex).expect("list again");
    assert!(after
        .iter()
        .find(|p| p.is_default)
        .expect("default")
        .content
        .contains("second"));
}

#[test]
fn copying_the_default_captures_its_content_and_then_stops_following_disk() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_codex_config(home, "model = \"snapshot-me\"\n");
    let database = db();

    let copied = snapshot_default_as_new_profile(&database, &AppType::Codex, "work");
    assert!(copied.content.contains("snapshot-me"));
    assert!(!copied.is_default);

    write_codex_config(home, "model = \"changed-after-copy\"\n");

    let profiles = list_profiles_with_live_default(&database, &AppType::Codex).expect("list");
    let template = profiles
        .iter()
        .find(|profile| profile.id == copied.id)
        .expect("copied profile present");
    assert!(template.content.contains("snapshot-me"));
    assert!(!template.content.contains("changed-after-copy"));
}

#[test]
fn saving_a_template_does_not_touch_the_harness() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_codex_config(home, "model = \"untouched\"\n");
    let database = db();

    snapshot_default_as_new_profile(&database, &AppType::Codex, "draft");

    assert!(read_codex_config(home).contains("untouched"));
}

#[test]
fn applying_a_template_writes_it_to_disk_and_the_default_follows() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_codex_config(
        home,
        "model_provider = \"custom\"\nmodel = \"before-apply\"\n",
    );
    let database = db();

    let template = snapshot_default_as_new_profile(&database, &AppType::Codex, "work");
    database
        .update_common_config_profile("codex", &template.id, "work", "model = \"after-apply\"\n")
        .expect("edit template");

    apply_profile_to_disk(&database, &AppType::Codex, &template.id).expect("apply template");

    let disk = read_codex_config(home);
    assert!(disk.contains("after-apply"));
    // 路由配置保持不变
    assert!(disk.contains("model_provider"));

    // default 立即跟随磁盘，不保留隐藏旧副本
    let profiles = list_profiles_with_live_default(&database, &AppType::Codex).expect("list");
    let default = profiles.iter().find(|p| p.is_default).expect("default");
    assert!(default.content.contains("after-apply"));
    assert!(!default.content.contains("before-apply"));
}

#[test]
fn editing_a_template_does_not_rewrite_the_harness_until_it_is_applied() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_codex_config(home, "model = \"live\"\n");
    let database = db();

    let template = snapshot_default_as_new_profile(&database, &AppType::Codex, "shared");
    database
        .update_common_config_profile("codex", &template.id, "shared", "model = \"edited\"\n")
        .expect("edit template");

    assert!(read_codex_config(home).contains("live"));
    assert!(!read_codex_config(home).contains("edited"));
}

#[test]
fn a_failed_apply_leaves_the_harness_configuration_unchanged() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    write_codex_config(home, "model_provider = \"custom\"\nmodel = \"intact\"\n");
    let database = db();

    let template = snapshot_default_as_new_profile(&database, &AppType::Codex, "broken");
    // 写入一段无法解析的内容，迫使应用失败
    database
        .update_common_config_profile(
            "codex",
            &template.id,
            "broken",
            "this is not valid toml = [",
        )
        .expect("edit template");

    let result =
        k_switch_lib::apply_profile_to_disk_transactional(&database, &AppType::Codex, &template.id);

    assert!(result.is_err());
    let disk = read_codex_config(home);
    assert!(disk.contains("intact"));
    assert!(disk.contains("model_provider"));
}

#[test]
fn listing_all_kinds_keeps_each_default_live_view_separate() {
    // 049 回归：加载全部档案(kind=None)时,全局 default 与供应商 default
    // 必须各取自己的实时视图,不能都被全局内容覆盖。
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    // 磁盘上同时有全局内容与激活供应商路由表的非身份键
    write_codex_config(
        home,
        concat!(
            "model_provider = \"custom\"\n",
            "model = \"global-model\"\n",
            "\n[model_providers.custom]\n",
            "base_url = \"https://example.invalid/v1\"\n",
            "request_max_retries = 6\n",
            "stream_idle_timeout_ms = 600000\n",
        ),
    );
    let database = db();

    let profiles = list_profiles_with_live_default(&database, &AppType::Codex)
        .expect("list all profiles with live defaults");
    let global_default = profiles
        .iter()
        .find(|p| p.kind == "global" && p.is_default)
        .expect("global default present");
    let provider_default = profiles
        .iter()
        .find(|p| p.kind == "provider" && p.is_default)
        .expect("provider default present");

    // 全局 default 内容含全局模型,不含 retry 键
    assert!(global_default.content.contains("global-model"));
    assert!(!global_default.content.contains("request_max_retries"));
    // 供应商 default 内容含激活路由表的非身份键(retry),不含身份字段与全局模型
    assert!(provider_default.content.contains("request_max_retries"));
    assert!(provider_default.content.contains("stream_idle_timeout_ms"));
    assert!(!provider_default.content.contains("base_url"));
    assert!(!provider_default.content.contains("global-model"));
}
