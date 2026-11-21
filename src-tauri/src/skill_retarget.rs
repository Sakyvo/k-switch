//! 共享 Skill 位置的首次接管
//!
//! Lite 不再持有私有 Skill 母本。首次运行时，把仍指向 CC Switch 母本目录的应用链接
//! 改指向共享 Skill 位置；原母本内容保留，官方版继续可用。
//! 实体目录、已指向共享位置的链接一律不动；无法建链时保持原状，绝不静默降级为复制。

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::{get_app_config_dir, get_home_dir};
use crate::discovery::{discover_skills, shared_skill_dir, SkillLocation};
use crate::services::skill::SkillService;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetargetReport {
    /// 已改指向共享位置的应用链接
    pub retargeted: Vec<PathBuf>,
    /// 共享位置已有同名不同内容，保留为独立变体、链接未动
    pub conflicts: Vec<PathBuf>,
    /// 无法建链（如 Windows 无符号链接权限），保持原状待重试
    pub failed: Vec<PathBuf>,
    /// 本次因已完成而未执行
    pub already_completed: bool,
}

#[cfg(feature = "test-hooks")]
static RETARGET_FAULT_AFTER: std::sync::OnceLock<std::sync::Mutex<Option<usize>>> =
    std::sync::OnceLock::new();

/// 让第 n 次重指向之后的一次操作失败，用于验证整体回滚
#[cfg(feature = "test-hooks")]
pub fn configure_retarget_fault_for_test(after: Option<usize>) {
    let slot = RETARGET_FAULT_AFTER.get_or_init(|| std::sync::Mutex::new(None));
    *slot.lock().expect("retarget fault lock poisoned") = after;
}

#[cfg(feature = "test-hooks")]
fn injected_fault(done_count: usize) -> Result<()> {
    let slot = RETARGET_FAULT_AFTER.get_or_init(|| std::sync::Mutex::new(None));
    let mut slot = slot.lock().expect("retarget fault lock poisoned");
    if *slot == Some(done_count) {
        *slot = None;
        return Err(anyhow!("Injected retarget failure"));
    }
    Ok(())
}

#[cfg(not(feature = "test-hooks"))]
fn injected_fault(_done_count: usize) -> Result<()> {
    Ok(())
}

fn completion_marker() -> PathBuf {
    get_app_config_dir().join("skills-retarget-completed")
}

/// 已知的 CC Switch 母本目录：官方实例与旧 Lite 私有 SSOT
fn master_roots() -> Vec<PathBuf> {
    vec![
        get_home_dir().join(".cc-switch").join("skills"),
        get_app_config_dir().join("skills"),
    ]
}

fn is_under_master(target: &Path) -> bool {
    master_roots()
        .iter()
        .any(|root| target.starts_with(root) && target != root)
}

fn copy_dir(src: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dest.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn remove_link(path: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        if fs::remove_dir(path).is_err() {
            fs::remove_file(path)?;
        }
    }
    #[cfg(not(windows))]
    {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(windows)]
fn create_link(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_dir(target, link)
}

#[cfg(not(windows))]
fn create_link(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

/// 一次已完成的重指向，整体失败时据此还原
struct Retargeted {
    link: PathBuf,
    original_target: PathBuf,
    /// 本次新复制进共享位置的目录，回滚时一并清除
    created_shared: Option<PathBuf>,
}

fn rollback(done: &[Retargeted]) {
    for item in done.iter().rev() {
        let _ = remove_link(&item.link);
        if let Err(error) = create_link(&item.original_target, &item.link) {
            log::error!("Failed to restore a skill link during rollback: {error}");
        }
        if let Some(created) = &item.created_shared {
            let _ = fs::remove_dir_all(created);
        }
    }
}

/// 首次运行时把指向 CC Switch 母本的应用链接改指向共享 Skill 位置
pub fn retarget_skill_masters() -> Result<RetargetReport> {
    let marker = completion_marker();
    if marker.exists() {
        return Ok(RetargetReport {
            already_completed: true,
            ..Default::default()
        });
    }

    let shared_root = shared_skill_dir();
    let mut report = RetargetReport::default();
    let mut done: Vec<Retargeted> = Vec::new();

    for instance in discover_skills()? {
        // 共享位置自身不参与；实体目录也不动
        if matches!(instance.location, SkillLocation::Shared) || !instance.is_symlink {
            continue;
        }
        let Some(target) = instance.link_target.clone() else {
            continue;
        };
        if !is_under_master(&target) {
            continue;
        }

        if let Err(error) = injected_fault(done.len()) {
            rollback(&done);
            return Err(error);
        }

        let destination = shared_root.join(&instance.directory);
        let mut created_shared = None;

        if destination.exists() {
            let same = SkillService::compute_dir_hash(&destination)
                .ok()
                .zip(SkillService::compute_dir_hash(&target).ok())
                .map(|(a, b)| a == b)
                .unwrap_or(false);
            if !same {
                // 保留为独立变体，链接原样不动
                report.conflicts.push(instance.path.clone());
                continue;
            }
        } else {
            fs::create_dir_all(&shared_root)?;
            if let Err(error) = copy_dir(&target, &destination)
                .with_context(|| format!("copy master {}", target.display()))
            {
                rollback(&done);
                return Err(error);
            }
            created_shared = Some(destination.clone());
        }

        if let Err(error) = remove_link(&instance.path) {
            if let Some(created) = created_shared {
                let _ = fs::remove_dir_all(created);
            }
            rollback(&done);
            return Err(anyhow!(
                "Failed to detach {}: {error}",
                instance.path.display()
            ));
        }

        match create_link(&destination, &instance.path) {
            Ok(()) => {
                report.retargeted.push(instance.path.clone());
                done.push(Retargeted {
                    link: instance.path.clone(),
                    original_target: target,
                    created_shared,
                });
            }
            Err(error) => {
                // 无法建链：恢复原链接，保持原状待重试，绝不降级为复制
                log::warn!(
                    "Cannot repoint {} to the shared Skill location: {error}",
                    instance.path.display()
                );
                if create_link(&target, &instance.path).is_err() {
                    rollback(&done);
                    return Err(anyhow!(
                        "Failed to restore {} after a link failure",
                        instance.path.display()
                    ));
                }
                if let Some(created) = created_shared {
                    let _ = fs::remove_dir_all(created);
                }
                report.failed.push(instance.path.clone());
            }
        }
    }

    if report.failed.is_empty() {
        fs::create_dir_all(get_app_config_dir())?;
        fs::write(&marker, b"1")?;
    }

    Ok(report)
}
