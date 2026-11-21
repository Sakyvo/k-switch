use std::fs;
use std::path::Path;

use k_switch_lib::{
    aggregate_skills, discover_skills, update_settings, AppSettings, AppType,
    SkillDiscoveryWatcher, SkillLocation,
};

#[path = "support.rs"]
mod support;
use support::{ensure_test_home, reset_test_fs, test_mutex};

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

fn write_skill(dir: &Path, name: &str, body: &str) {
    fs::create_dir_all(dir).expect("create skill dir");
    fs::write(
        dir.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: Test skill\n---\n{body}"),
    )
    .expect("write SKILL.md");
}

#[test]
fn a_skill_directory_inside_an_application_is_discovered() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".claude").join("skills").join("alpha"),
        "Alpha",
        "",
    );

    let items = discover_skills().expect("discover skills");

    let alpha: Vec<_> = items.iter().filter(|i| i.directory == "alpha").collect();
    assert_eq!(alpha.len(), 1);
    assert_eq!(alpha[0].location, SkillLocation::App(AppType::Claude));
    assert_eq!(alpha[0].name, "Alpha");
}

#[test]
fn identical_content_across_applications_aggregates_into_one_variant() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".claude").join("skills").join("beta"),
        "Beta",
        "",
    );
    write_skill(&home.join(".codex").join("skills").join("beta"), "Beta", "");

    let variants = aggregate_skills(discover_skills().expect("discover skills"));
    let beta: Vec<_> = variants.iter().filter(|v| v.name == "Beta").collect();

    assert_eq!(beta.len(), 1);
    let locations: Vec<String> = beta[0].instances.iter().map(|i| i.location.id()).collect();
    assert!(locations.contains(&"claude".to_string()));
    assert!(locations.contains(&"codex".to_string()));
    assert!(!beta[0].has_directory_difference);
}

#[test]
fn same_name_with_different_content_stays_two_variants() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".claude").join("skills").join("gamma"),
        "Gamma",
        "claude body",
    );
    write_skill(
        &home.join(".codex").join("skills").join("gamma"),
        "Gamma",
        "codex body",
    );

    let variants = aggregate_skills(discover_skills().expect("discover skills"));
    let gamma: Vec<_> = variants
        .iter()
        .filter(|v| v.instances.iter().any(|i| i.directory == "gamma"))
        .collect();

    assert_eq!(gamma.len(), 2);
    assert!(gamma.iter().all(|v| v.instances.len() == 1));
}

#[test]
fn identical_content_in_differently_named_directories_marks_the_difference() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".claude").join("skills").join("delta"),
        "Delta",
        "shared body",
    );
    write_skill(
        &home.join(".codex").join("skills").join("delta-renamed"),
        "Delta",
        "shared body",
    );

    let variants = aggregate_skills(discover_skills().expect("discover skills"));
    let delta: Vec<_> = variants.iter().filter(|v| v.name == "Delta").collect();

    assert_eq!(delta.len(), 1);
    assert!(delta[0].has_directory_difference);
    assert_eq!(
        delta[0].directories,
        vec!["delta".to_string(), "delta-renamed".to_string()]
    );
}

#[test]
fn the_shared_skill_location_participates_in_discovery() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".agents").join("skills").join("epsilon"),
        "Epsilon",
        "",
    );

    let items = discover_skills().expect("discover skills");
    let epsilon = items
        .iter()
        .find(|i| i.directory == "epsilon")
        .expect("shared skill discovered");

    assert_eq!(epsilon.location, SkillLocation::Shared);
}

#[test]
fn absent_directories_are_empty_and_are_not_created() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let items = discover_skills().expect("discover skills");

    assert!(items.is_empty());
    assert!(!home.join(".claude").join("skills").exists());
    assert!(!home.join(".agents").join("skills").exists());
}

#[test]
fn openclaw_is_not_scanned_for_skills() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".openclaw").join("skills").join("zeta"),
        "Zeta",
        "",
    );

    let items = discover_skills().expect("discover skills");

    assert!(items.iter().all(|i| i.directory != "zeta"));
}

#[test]
fn a_directory_without_skill_md_is_not_a_discovered_item() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    fs::create_dir_all(home.join(".claude").join("skills").join("not-a-skill"))
        .expect("create plain dir");

    let items = discover_skills().expect("discover skills");

    assert!(items.is_empty());
}

#[test]
fn a_custom_configuration_directory_participates_in_discovery() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let custom = home.join("custom-claude");
    write_skill(&custom.join("skills").join("eta"), "Eta", "");

    update_settings(AppSettings {
        claude_config_dir: Some(custom.to_string_lossy().to_string()),
        ..AppSettings::default()
    })
    .expect("apply custom claude directory");

    let items = discover_skills().expect("discover skills");
    let eta = items
        .iter()
        .find(|i| i.directory == "eta")
        .expect("custom directory skill discovered");

    assert_eq!(eta.location, SkillLocation::App(AppType::Claude));
    assert!(eta.path.starts_with(&custom));
}

#[test]
fn a_symlinked_skill_reports_its_external_target() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    let source = home.join(".agents").join("skills").join("theta");
    write_skill(&source, "Theta", "");
    let app_dir = home.join(".claude").join("skills");
    fs::create_dir_all(&app_dir).expect("create app skills dir");

    if !link_dir(&source, &app_dir.join("theta")) {
        return;
    }

    let items = discover_skills().expect("discover skills");
    let linked = items
        .iter()
        .find(|i| i.location == SkillLocation::App(AppType::Claude) && i.directory == "theta")
        .expect("linked skill discovered");

    assert!(linked.is_symlink);
    assert_eq!(linked.link_target.as_deref(), Some(source.as_path()));
}

#[test]
fn an_external_change_is_observed_while_the_watcher_is_active() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    fs::create_dir_all(home.join(".claude").join("skills")).expect("create app skills dir");

    let (tx, rx) = std::sync::mpsc::channel();
    let watcher = SkillDiscoveryWatcher::watch(move || {
        let _ = tx.send(());
    })
    .expect("start watcher");

    write_skill(
        &home.join(".claude").join("skills").join("iota"),
        "Iota",
        "",
    );

    rx.recv_timeout(std::time::Duration::from_secs(10))
        .expect("external change observed");

    drop(watcher);
}

#[test]
fn dropping_the_watcher_stops_further_notifications() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();
    fs::create_dir_all(home.join(".claude").join("skills")).expect("create app skills dir");

    let (tx, rx) = std::sync::mpsc::channel();
    let watcher = SkillDiscoveryWatcher::watch(move || {
        let _ = tx.send(());
    })
    .expect("start watcher");
    drop(watcher);

    write_skill(
        &home.join(".claude").join("skills").join("kappa"),
        "Kappa",
        "",
    );

    assert!(rx.recv_timeout(std::time::Duration::from_secs(2)).is_err());
}
