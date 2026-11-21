use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use k_switch_lib::{
    delete_mcp_variant, delete_skill_variant, discover_mcp, discover_skills, AppType, Database,
};

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

fn db() -> Arc<Database> {
    Arc::new(Database::init().expect("init test database"))
}

fn write_skill(dir: &Path, name: &str, body: &str) {
    fs::create_dir_all(dir).expect("create skill dir");
    fs::write(
        dir.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: Test skill\n---\n{body}"),
    )
    .expect("write SKILL.md");
}

#[cfg(unix)]
fn link_dir(target: &Path, link: &Path) -> bool {
    std::os::unix::fs::symlink(target, link).expect("create dir symlink");
    true
}

#[cfg(windows)]
fn link_dir(target: &Path, link: &Path) -> bool {
    match std::os::windows::fs::symlink_dir(target, link) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            eprintln!("skipping symlink assertion: {error}");
            false
        }
        Err(error) => panic!("create dir symlink: {error}"),
    }
}

fn paths_of(content_hash: &str) -> Vec<PathBuf> {
    discover_skills()
        .expect("discover skills")
        .into_iter()
        .filter(|item| item.content_hash == content_hash)
        .map(|item| item.path)
        .collect()
}

#[test]
fn deleting_a_variant_removes_every_instance_across_applications() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("alpha"), "A", "x");
    write_skill(&home.join(".codex").join("skills").join("alpha"), "A", "x");

    let hash = discover_skills().expect("discover")[0].content_hash.clone();
    let expected = paths_of(&hash);
    assert_eq!(expected.len(), 2);

    let report = delete_skill_variant(&db(), &hash, &expected).expect("delete variant");

    assert!(!home.join(".claude").join("skills").join("alpha").exists());
    assert!(!home.join(".codex").join("skills").join("alpha").exists());

    // 删除前已备份，内容可恢复
    let backed_up: Vec<_> = fs::read_dir(&report.backup_dir)
        .expect("read backup dir")
        .filter_map(Result::ok)
        .collect();
    assert_eq!(backed_up.len(), 2);
    assert!(backed_up
        .iter()
        .all(|entry| entry.path().join("SKILL.md").exists()));
}

#[test]
fn deleting_a_variant_leaves_a_same_name_variant_with_other_content_untouched() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".claude").join("skills").join("beta"),
        "B",
        "claude body",
    );
    write_skill(
        &home.join(".codex").join("skills").join("beta"),
        "B",
        "codex body",
    );

    let claude_hash = discover_skills()
        .expect("discover")
        .into_iter()
        .find(|item| item.path.starts_with(home.join(".claude")))
        .expect("claude instance")
        .content_hash;
    let expected = paths_of(&claude_hash);

    delete_skill_variant(&db(), &claude_hash, &expected).expect("delete variant");

    assert!(!home.join(".claude").join("skills").join("beta").exists());
    assert!(home.join(".codex").join("skills").join("beta").exists());
}

#[test]
fn deleting_a_symlinked_instance_removes_the_link_but_not_its_target() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let target = home.join("external").join("gamma");
    write_skill(&target, "G", "");
    let app_dir = home.join(".claude").join("skills");
    fs::create_dir_all(&app_dir).expect("create app skills dir");
    if !link_dir(&target, &app_dir.join("gamma")) {
        return;
    }

    let hash = discover_skills().expect("discover")[0].content_hash.clone();
    let expected = paths_of(&hash);

    delete_skill_variant(&db(), &hash, &expected).expect("delete variant");

    assert!(!app_dir.join("gamma").exists());
    assert!(target.join("SKILL.md").exists());
}

#[test]
fn deletion_is_refused_when_the_disk_changed_since_the_view_was_read() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("delta"), "D", "");
    let hash = discover_skills().expect("discover")[0].content_hash.clone();
    let stale = paths_of(&hash);

    // 外部又把同一变体分发到了另一个应用
    write_skill(&home.join(".codex").join("skills").join("delta"), "D", "");

    let result = delete_skill_variant(&db(), &hash, &stale);

    assert!(result.is_err());
    assert!(home.join(".claude").join("skills").join("delta").exists());
    assert!(home.join(".codex").join("skills").join("delta").exists());
}

#[test]
fn deleting_an_mcp_variant_removes_only_that_entry_from_each_file() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    fs::write(
        home.join(".claude.json"),
        r#"{"other":"keep","mcpServers":{"doomed":{"command":"x"},"kept":{"command":"y"}}}"#,
    )
    .expect("write claude config");

    let doomed = discover_mcp()
        .expect("discover mcp")
        .into_iter()
        .find(|i| i.name == "doomed")
        .expect("doomed discovered");
    let expected = vec![(AppType::Claude, doomed.config_path.clone())];

    delete_mcp_variant(&db(), "doomed", &doomed.content_hash, &expected).expect("delete mcp");

    let text = fs::read_to_string(home.join(".claude.json")).expect("read claude config");
    let value: serde_json::Value = serde_json::from_str(&text).expect("parse");
    assert!(value["mcpServers"]["doomed"].is_null());
    assert_eq!(value["mcpServers"]["kept"]["command"], "y");
    assert_eq!(value["other"], "keep");
}

#[test]
fn a_deletion_that_cannot_complete_leaves_every_instance_in_place() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("eps"), "E", "x");
    write_skill(&home.join(".codex").join("skills").join("eps"), "E", "x");

    let hash = discover_skills().expect("discover")[0].content_hash.clone();
    let mut expected = paths_of(&hash);
    // 混入一个不存在的实例，迫使删除在中途失败
    expected.push(home.join(".gemini").join("skills").join("missing"));

    let result = delete_skill_variant(&db(), &hash, &expected);

    assert!(result.is_err());
    assert!(home.join(".claude").join("skills").join("eps").exists());
    assert!(home.join(".codex").join("skills").join("eps").exists());
}

#[test]
fn an_explicit_mcp_deletion_includes_the_claude_desktop_instance() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    fs::write(
        home.join(".claude.json"),
        r#"{"mcpServers":{"shared":{"command":"same"}}}"#,
    )
    .expect("write claude config");

    let desktop_dir = home.join("AppData").join("Roaming").join("Claude");
    fs::create_dir_all(&desktop_dir).expect("create claude desktop dir");
    fs::write(
        desktop_dir.join("claude_desktop_config.json"),
        r#"{"mcpServers":{"shared":{"command":"same"}}}"#,
    )
    .expect("write claude desktop config");

    let instances: Vec<_> = discover_mcp()
        .expect("discover mcp")
        .into_iter()
        .filter(|i| i.name == "shared")
        .collect();
    assert_eq!(instances.len(), 2);
    let hash = instances[0].content_hash.clone();
    let expected: Vec<(AppType, PathBuf)> = instances
        .iter()
        .map(|i| (i.app.clone(), i.config_path.clone()))
        .collect();

    delete_mcp_variant(&db(), "shared", &hash, &expected).expect("delete mcp variant");

    let desktop_text =
        fs::read_to_string(desktop_dir.join("claude_desktop_config.json")).expect("read desktop");
    let desktop: serde_json::Value = serde_json::from_str(&desktop_text).expect("parse desktop");
    assert!(desktop["mcpServers"]["shared"].is_null());
}

#[test]
fn deletion_clears_the_auxiliary_metadata_of_the_removed_skill() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("zeta"), "Z", "");
    let database = db();
    database
        .save_skill(&k_switch_lib::InstalledSkill {
            id: "zeta-record".to_string(),
            name: "Z".to_string(),
            description: None,
            directory: "zeta".to_string(),
            repo_owner: None,
            repo_name: None,
            repo_branch: None,
            readme_url: None,
            apps: Default::default(),
            installed_at: 0,
            content_hash: None,
            updated_at: 0,
        })
        .expect("seed skill metadata");

    let hash = discover_skills().expect("discover")[0].content_hash.clone();
    let expected = paths_of(&hash);

    delete_skill_variant(&database, &hash, &expected).expect("delete variant");

    assert!(database
        .get_all_installed_skills()
        .expect("read metadata")
        .is_empty());
}

#[test]
fn removing_a_single_instance_leaves_the_other_applications_untouched() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("solo"), "S", "x");
    write_skill(&home.join(".codex").join("skills").join("solo"), "S", "x");

    let claude_path = home.join(".claude").join("skills").join("solo");
    k_switch_lib::delete_skill_instance(&db(), &claude_path).expect("remove instance");

    assert!(!claude_path.exists());
    assert!(home.join(".codex").join("skills").join("solo").exists());
}
