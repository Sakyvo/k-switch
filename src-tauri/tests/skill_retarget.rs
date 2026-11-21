use std::fs;
use std::path::Path;

use k_switch_lib::{
    discover_skills, retarget_skill_masters, shared_skill_dir, AppType, SkillLocation,
};

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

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

#[test]
fn a_link_into_a_cc_switch_master_is_retargeted_to_the_shared_location() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let master = home.join(".cc-switch").join("skills").join("alpha");
    write_skill(&master, "A", "master body");
    let app_dir = home.join(".claude").join("skills");
    fs::create_dir_all(&app_dir).expect("create app skills dir");
    if !link_dir(&master, &app_dir.join("alpha")) {
        return;
    }

    let report = retarget_skill_masters().expect("retarget");

    assert_eq!(report.retargeted.len(), 1);
    assert!(shared_skill_dir().join("alpha").join("SKILL.md").exists());
    // 原母本内容保留，官方版继续可用
    assert!(master.join("SKILL.md").exists());

    let linked = discover_skills()
        .expect("discover")
        .into_iter()
        .find(|item| {
            item.location == SkillLocation::App(AppType::Claude) && item.directory == "alpha"
        })
        .expect("app instance");
    assert_eq!(
        linked.link_target.as_deref(),
        Some(shared_skill_dir().join("alpha").as_path())
    );
}

#[test]
fn a_link_that_already_resolves_to_the_shared_location_is_left_alone() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let shared = shared_skill_dir().join("beta");
    write_skill(&shared, "B", "");
    let app_dir = home.join(".claude").join("skills");
    fs::create_dir_all(&app_dir).expect("create app skills dir");
    if !link_dir(&shared, &app_dir.join("beta")) {
        return;
    }

    let report = retarget_skill_masters().expect("retarget");

    assert!(report.retargeted.is_empty());
}

#[test]
fn a_plain_skill_directory_is_never_converted_into_a_link() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let plain = home.join(".claude").join("skills").join("gamma");
    write_skill(&plain, "G", "");

    let report = retarget_skill_masters().expect("retarget");

    assert!(report.retargeted.is_empty());
    assert!(!shared_skill_dir().join("gamma").exists());
    assert!(fs::symlink_metadata(&plain)
        .expect("stat")
        .file_type()
        .is_dir());
}

#[test]
fn a_shared_name_holding_different_content_is_kept_as_a_separate_variant() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&shared_skill_dir().join("delta"), "D", "already here");
    let master = home.join(".cc-switch").join("skills").join("delta");
    write_skill(&master, "D", "different master body");
    let app_dir = home.join(".claude").join("skills");
    fs::create_dir_all(&app_dir).expect("create app skills dir");
    if !link_dir(&master, &app_dir.join("delta")) {
        return;
    }

    let report = retarget_skill_masters().expect("retarget");

    assert!(report.retargeted.is_empty());
    assert_eq!(report.conflicts.len(), 1);
    // 共享位置的既有内容未被覆盖，应用链接也未改动
    let shared_body =
        fs::read_to_string(shared_skill_dir().join("delta").join("SKILL.md")).expect("read shared");
    assert!(shared_body.contains("already here"));
}

#[test]
fn the_retarget_runs_once_and_records_its_completion() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let master = home.join(".cc-switch").join("skills").join("eps");
    write_skill(&master, "E", "");
    let app_dir = home.join(".claude").join("skills");
    fs::create_dir_all(&app_dir).expect("create app skills dir");
    if !link_dir(&master, &app_dir.join("eps")) {
        return;
    }

    let first = retarget_skill_masters().expect("first retarget");
    assert_eq!(first.retargeted.len(), 1);

    let second = retarget_skill_masters().expect("second retarget");
    assert!(second.already_completed);
    assert!(second.retargeted.is_empty());
}

#[cfg(feature = "test-hooks")]
#[test]
fn a_failure_part_way_through_rolls_the_whole_retarget_back() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let app_dir = home.join(".claude").join("skills");
    fs::create_dir_all(&app_dir).expect("create app skills dir");
    for name in ["one", "two"] {
        let master = home.join(".cc-switch").join("skills").join(name);
        write_skill(&master, name, "");
        if !link_dir(&master, &app_dir.join(name)) {
            return;
        }
    }

    // 第一项成功后注入失败
    k_switch_lib::configure_retarget_fault_for_test(Some(1));
    let result = retarget_skill_masters();
    k_switch_lib::configure_retarget_fault_for_test(None);

    assert!(result.is_err());
    // 全部还原：共享位置没有残留，链接仍指向原母本
    assert!(!shared_skill_dir().join("one").exists());
    for name in ["one", "two"] {
        let link = app_dir.join(name);
        assert_eq!(
            fs::read_link(&link).expect("read link"),
            home.join(".cc-switch").join("skills").join(name)
        );
    }
}
