use std::fs;
use std::path::{Path, PathBuf};

use k_switch_lib::{
    discover_skills, distribute_skill_variant, AppType, ConflictResolution, DistributionMode,
    DistributionTarget, SkillLocation,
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

fn source_of(directory: &str) -> (String, PathBuf) {
    let item = discover_skills()
        .expect("discover skills")
        .into_iter()
        .find(|i| i.directory == directory)
        .expect("source discovered");
    (item.content_hash, item.path)
}

fn target(location: SkillLocation) -> DistributionTarget {
    DistributionTarget {
        location,
        directory: None,
        resolution: ConflictResolution::KeepDestination,
    }
}

#[test]
fn distribution_copies_a_variant_into_the_chosen_application() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("alpha"), "A", "x");
    let (hash, source) = source_of("alpha");

    let report = distribute_skill_variant(
        &hash,
        &source,
        &[target(SkillLocation::App(AppType::Codex))],
        DistributionMode::Copy,
    )
    .expect("distribute");

    assert_eq!(report.written.len(), 1);
    assert!(home
        .join(".codex")
        .join("skills")
        .join("alpha")
        .join("SKILL.md")
        .exists());
}

#[test]
fn a_destination_holding_identical_content_is_skipped_without_writing() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("beta"), "B", "x");
    write_skill(&home.join(".codex").join("skills").join("beta"), "B", "x");
    let (hash, source) = source_of("beta");

    let report = distribute_skill_variant(
        &hash,
        &source,
        &[target(SkillLocation::App(AppType::Codex))],
        DistributionMode::Copy,
    )
    .expect("distribute");

    assert!(report.written.is_empty());
    assert_eq!(report.skipped.len(), 1);
}

#[test]
fn a_same_name_conflict_keeps_the_destination_when_so_resolved() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".claude").join("skills").join("gamma"),
        "G",
        "source body",
    );
    write_skill(
        &home.join(".codex").join("skills").join("gamma"),
        "G",
        "destination body",
    );
    let (hash, source) = source_of("gamma");
    let source_hash = hash.clone();

    distribute_skill_variant(
        &source_hash,
        &source,
        &[DistributionTarget {
            location: SkillLocation::App(AppType::Codex),
            directory: None,
            resolution: ConflictResolution::KeepDestination,
        }],
        DistributionMode::Copy,
    )
    .expect("distribute");

    let destination = fs::read_to_string(
        home.join(".codex")
            .join("skills")
            .join("gamma")
            .join("SKILL.md"),
    )
    .expect("read destination");
    assert!(destination.contains("destination body"));
}

#[test]
fn a_same_name_conflict_overwrites_when_so_resolved_and_backs_up_first() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(
        &home.join(".claude").join("skills").join("delta"),
        "D",
        "source body",
    );
    write_skill(
        &home.join(".codex").join("skills").join("delta"),
        "D",
        "destination body",
    );
    let (hash, source) = source_of("delta");

    let report = distribute_skill_variant(
        &hash,
        &source,
        &[DistributionTarget {
            location: SkillLocation::App(AppType::Codex),
            directory: None,
            resolution: ConflictResolution::OverwriteWithSource,
        }],
        DistributionMode::Copy,
    )
    .expect("distribute");

    let destination = fs::read_to_string(
        home.join(".codex")
            .join("skills")
            .join("delta")
            .join("SKILL.md"),
    )
    .expect("read destination");
    assert!(destination.contains("source body"));
    assert!(report.backup_dir.exists());
}

#[test]
fn a_chosen_target_directory_name_is_used_and_path_traversal_is_refused() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("eps"), "E", "x");
    let (hash, source) = source_of("eps");

    distribute_skill_variant(
        &hash,
        &source,
        &[DistributionTarget {
            location: SkillLocation::App(AppType::Codex),
            directory: Some("renamed-eps".to_string()),
            resolution: ConflictResolution::KeepDestination,
        }],
        DistributionMode::Copy,
    )
    .expect("distribute");
    assert!(home
        .join(".codex")
        .join("skills")
        .join("renamed-eps")
        .join("SKILL.md")
        .exists());

    let unsafe_result = distribute_skill_variant(
        &hash,
        &source,
        &[DistributionTarget {
            location: SkillLocation::App(AppType::Gemini),
            directory: Some("../escaped".to_string()),
            resolution: ConflictResolution::KeepDestination,
        }],
        DistributionMode::Copy,
    );
    assert!(unsafe_result.is_err());
    assert!(!home.join(".gemini").join("escaped").exists());
}

#[test]
fn a_failing_target_rolls_the_whole_batch_back() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("zeta"), "Z", "x");
    let (hash, source) = source_of("zeta");

    let result = distribute_skill_variant(
        &hash,
        &source,
        &[
            target(SkillLocation::App(AppType::Codex)),
            DistributionTarget {
                location: SkillLocation::App(AppType::Gemini),
                directory: Some("../escaped".to_string()),
                resolution: ConflictResolution::KeepDestination,
            },
        ],
        DistributionMode::Copy,
    );

    assert!(result.is_err());
    assert!(!home.join(".codex").join("skills").join("zeta").exists());
}

#[test]
fn claude_desktop_is_not_an_ordinary_distribution_target() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("eta"), "E", "x");
    let (hash, source) = source_of("eta");

    // SkillLocation 本身不包含 Claude Desktop，因此分发范围天然排除它
    let locations: Vec<String> = [
        SkillLocation::App(AppType::Claude),
        SkillLocation::App(AppType::Codex),
        SkillLocation::App(AppType::Gemini),
        SkillLocation::App(AppType::OpenCode),
        SkillLocation::App(AppType::Hermes),
        SkillLocation::Shared,
    ]
    .iter()
    .map(|l| l.id())
    .collect();
    assert!(!locations.contains(&"claude-desktop".to_string()));

    distribute_skill_variant(
        &hash,
        &source,
        &[target(SkillLocation::Shared)],
        DistributionMode::Copy,
    )
    .expect("distribute to shared location");
    assert!(home
        .join(".agents")
        .join("skills")
        .join("eta")
        .join("SKILL.md")
        .exists());
}

#[test]
fn copy_mode_creates_instances_that_evolve_independently() {
    let _guard = test_mutex().lock().expect("acquire test mutex");
    reset_test_fs();
    let home = ensure_test_home();

    write_skill(&home.join(".claude").join("skills").join("theta"), "T", "x");
    let (hash, source) = source_of("theta");

    distribute_skill_variant(
        &hash,
        &source,
        &[target(SkillLocation::App(AppType::Codex))],
        DistributionMode::Copy,
    )
    .expect("distribute");

    write_skill(
        &home.join(".claude").join("skills").join("theta"),
        "T",
        "changed after distribution",
    );

    let copied = fs::read_to_string(
        home.join(".codex")
            .join("skills")
            .join("theta")
            .join("SKILL.md"),
    )
    .expect("read copy");
    assert!(!copied.contains("changed after distribution"));
}
