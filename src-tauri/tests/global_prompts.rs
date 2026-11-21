use std::fs;

use k_switch_lib::{read_global_prompt_file, save_global_prompt_file, GlobalPromptFileWatcher};
use tempfile::tempdir;

#[cfg(unix)]
fn create_file_symlink(target: &std::path::Path, link: &std::path::Path) -> bool {
    std::os::unix::fs::symlink(target, link).expect("create file symlink");
    true
}

#[cfg(windows)]
fn create_file_symlink(target: &std::path::Path, link: &std::path::Path) -> bool {
    match std::os::windows::fs::symlink_file(target, link) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            eprintln!("skipping symlink assertion: {error}");
            false
        }
        Err(error) => panic!("create file symlink: {error}"),
    }
}

#[test]
fn existing_global_prompt_is_read_as_exact_utf8_text() {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("AGENTS.md");
    let expected = "  first line\n\n最后一行  \n";
    fs::write(&path, expected).expect("write prompt");

    let snapshot = read_global_prompt_file(&path).expect("read prompt");

    assert!(snapshot.exists);
    assert_eq!(snapshot.content, expected);
    assert_eq!(snapshot.path, path);
}

#[test]
fn absent_global_prompt_reads_as_empty_without_creating_a_file() {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("CLAUDE.md");

    let snapshot = read_global_prompt_file(&path).expect("read missing prompt");

    assert!(!snapshot.exists);
    assert_eq!(snapshot.content, "");
    assert_eq!(snapshot.path, path);
    assert!(!path.exists());
}

#[test]
fn save_creates_a_missing_prompt_and_preserves_all_whitespace() {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("nested").join("GEMINI.md");
    let content = "  leading\nbody\ntrailing  \n\n";

    let snapshot = save_global_prompt_file(&path, content).expect("save prompt");

    assert!(snapshot.exists);
    assert_eq!(snapshot.content, content);
    assert_eq!(
        fs::read_to_string(&path).expect("read saved prompt"),
        content
    );
}

#[test]
fn save_follows_a_symbolic_link_without_replacing_it() {
    let dir = tempdir().expect("temp dir");
    let target = dir.path().join("managed-prompt.md");
    let link = dir.path().join("AGENTS.md");
    fs::write(&target, "disk version").expect("write target");
    if !create_file_symlink(&target, &link) {
        return;
    }

    let before = read_global_prompt_file(&link).expect("read linked prompt");
    assert_eq!(before.content, "disk version");

    save_global_prompt_file(&link, "lite version").expect("save linked prompt");

    assert!(fs::symlink_metadata(&link)
        .expect("link metadata")
        .file_type()
        .is_symlink());
    assert_eq!(
        fs::read_to_string(&target).expect("read target"),
        "lite version"
    );
}

#[test]
fn save_re_resolves_a_retargeted_symbolic_link() {
    let dir = tempdir().expect("temp dir");
    let first_target = dir.path().join("first.md");
    let second_target = dir.path().join("second.md");
    let link = dir.path().join("AGENTS.md");
    fs::write(&first_target, "first").expect("write first target");
    fs::write(&second_target, "second").expect("write second target");
    if !create_file_symlink(&first_target, &link) {
        return;
    }

    save_global_prompt_file(&link, "first updated").expect("save first target");
    fs::remove_file(&link).expect("remove old link");
    assert!(create_file_symlink(&second_target, &link));

    save_global_prompt_file(&link, "second updated").expect("save second target");

    assert_eq!(fs::read_to_string(&first_target).unwrap(), "first updated");
    assert_eq!(
        fs::read_to_string(&second_target).unwrap(),
        "second updated"
    );
    assert!(fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink());
}

#[test]
fn broken_symbolic_link_refuses_save_without_replacing_the_link() {
    let dir = tempdir().expect("temp dir");
    let missing_target = dir.path().join("missing.md");
    let link = dir.path().join("CLAUDE.md");
    if !create_file_symlink(&missing_target, &link) {
        return;
    }

    let error = save_global_prompt_file(&link, "unsaved draft").expect_err("broken link");

    assert!(fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink());
    assert!(!missing_target.exists());
    assert!(error.to_string().contains(&link.display().to_string()));
    assert!(!error.to_string().contains("unsaved draft"));
}

#[test]
fn unreadable_symbolic_link_target_refuses_save_without_overwriting_it() {
    let dir = tempdir().expect("temp dir");
    let target = dir.path().join("non-utf8.md");
    let link = dir.path().join("AGENTS.md");
    let original = [0xff, 0xfe, 0xfd];
    fs::write(&target, original).expect("write non-UTF-8 target");
    if !create_file_symlink(&target, &link) {
        return;
    }

    let error =
        save_global_prompt_file(&link, "must not overwrite").expect_err("unreadable linked target");

    assert!(fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read(&target).unwrap(), original);
    assert!(error.to_string().contains(&link.display().to_string()));
    assert!(!error.to_string().contains("must not overwrite"));
}

#[test]
fn watcher_reports_an_external_file_edit() {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("AGENTS.md");
    fs::write(&path, "before").expect("write prompt");
    let (tx, rx) = std::sync::mpsc::channel();
    let _watcher = GlobalPromptFileWatcher::watch(path.clone(), move |changed_path| {
        tx.send(changed_path).expect("send changed path");
    })
    .expect("start watcher");

    fs::write(&path, "after").expect("edit prompt");

    let changed_path = rx
        .recv_timeout(std::time::Duration::from_secs(2))
        .expect("watch event");
    assert_eq!(changed_path, path);
    assert_eq!(
        read_global_prompt_file(&changed_path)
            .expect("read edited prompt")
            .content,
        "after"
    );
}

#[test]
fn watcher_reports_external_deletion() {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("GEMINI.md");
    fs::write(&path, "before").expect("write prompt");
    let (tx, rx) = std::sync::mpsc::channel();
    let _watcher = GlobalPromptFileWatcher::watch(path.clone(), move |changed_path| {
        tx.send(changed_path).expect("send changed path");
    })
    .expect("start watcher");

    fs::remove_file(&path).expect("delete prompt");

    let changed_path = rx
        .recv_timeout(std::time::Duration::from_secs(2))
        .expect("watch deletion");
    assert_eq!(changed_path, path);
    let snapshot = read_global_prompt_file(&changed_path).expect("read deleted prompt");
    assert!(!snapshot.exists);
    assert_eq!(snapshot.content, "");
}

#[test]
fn watcher_follows_symbolic_link_retargeting() {
    let dir = tempdir().expect("temp dir");
    let first_target = dir.path().join("first.md");
    let second_target = dir.path().join("second.md");
    let link = dir.path().join("CLAUDE.md");
    fs::write(&first_target, "first").expect("write first target");
    fs::write(&second_target, "second").expect("write second target");
    if !create_file_symlink(&first_target, &link) {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let _watcher = GlobalPromptFileWatcher::watch(link.clone(), move |changed_path| {
        tx.send(changed_path).expect("send changed path");
    })
    .expect("start watcher");

    fs::remove_file(&link).expect("remove first link");
    assert!(create_file_symlink(&second_target, &link));

    let changed_path = rx
        .recv_timeout(std::time::Duration::from_secs(2))
        .expect("watch retarget");
    assert_eq!(changed_path, link);
    assert_eq!(
        read_global_prompt_file(&changed_path)
            .expect("read retargeted prompt")
            .content,
        "second"
    );
}
