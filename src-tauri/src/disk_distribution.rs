//! 显式分发
//!
//! 把一个磁盘发现项复制或链接到用户选定的其它位置。分发是一次性动作，
//! 完成后各位置的磁盘项独立演进，不建立持续同步关系。

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};

use crate::discovery::{shared_skill_dir, SkillLocation};
use crate::services::skill::SkillService;

/// 分发方式。链接让多处共享同一实体，复制产生彼此独立的实例。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DistributionMode {
    Copy,
    Link,
}

/// 同名冲突的处理方式。绝不做字段级合并。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictResolution {
    KeepDestination,
    OverwriteWithSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistributionTarget {
    pub location: SkillLocation,
    /// 可选的目标目录名；缺省沿用来源目录名
    pub directory: Option<String>,
    pub resolution: ConflictResolution,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistributionReport {
    /// 实际写入的目标路径
    pub written: Vec<PathBuf>,
    /// 因内容已一致而跳过的目标
    pub skipped: Vec<PathBuf>,
    /// 因用户选择保留目标而未写入的目标
    pub kept: Vec<PathBuf>,
    pub backup_dir: PathBuf,
}

fn distribution_backup_dir() -> Result<PathBuf> {
    let root = crate::config::get_app_config_dir().join("distribution-backups");
    fs::create_dir_all(&root)?;
    for attempt in 0..1000 {
        let candidate = root.join(format!("batch-{attempt}"));
        if !candidate.exists() {
            fs::create_dir_all(&candidate)?;
            return Ok(candidate);
        }
    }
    Err(anyhow!(
        "Failed to allocate a distribution backup directory"
    ))
}

/// 校验目标目录名：必须是单段、无路径穿越的普通名字
fn sanitize_directory_name(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("Target directory name must not be empty"));
    }
    if trimmed.contains('/') || trimmed.contains('\\') {
        return Err(anyhow!("Target directory name must be a single segment"));
    }
    if trimmed == "." || trimmed == ".." {
        return Err(anyhow!("Target directory name must not traverse paths"));
    }
    if Path::new(trimmed).is_absolute() {
        return Err(anyhow!("Target directory name must not be absolute"));
    }
    Ok(trimmed.to_string())
}

fn location_dir(location: &SkillLocation) -> Result<PathBuf> {
    match location {
        SkillLocation::App(app) => SkillService::get_app_skills_dir(app),
        SkillLocation::Shared => Ok(shared_skill_dir()),
    }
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

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|meta| meta.file_type().is_symlink())
        .unwrap_or(false)
}

fn remove_path(path: &Path) -> Result<()> {
    if is_symlink(path) {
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
        return Ok(());
    }
    if path.is_dir() {
        fs::remove_dir_all(path)?;
    } else if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(windows)]
fn create_link(target: &Path, link: &Path) -> Result<()> {
    std::os::windows::fs::symlink_dir(target, link)?;
    Ok(())
}

#[cfg(not(windows))]
fn create_link(target: &Path, link: &Path) -> Result<()> {
    std::os::unix::fs::symlink(target, link)?;
    Ok(())
}

/// 分发过程中已改动的目标，失败时据此整批回滚
enum Undo {
    Created(PathBuf),
    Replaced { path: PathBuf, backup: PathBuf },
}

fn rollback(undos: &[Undo]) {
    for undo in undos.iter().rev() {
        let outcome = match undo {
            Undo::Created(path) => remove_path(path),
            Undo::Replaced { path, backup } => {
                let _ = remove_path(path);
                copy_dir(backup, path)
            }
        };
        if let Err(error) = outcome {
            log::error!("Failed to roll back a distributed instance: {error}");
        }
    }
}

/// 把一个 Skill 变体分发到选定位置
pub fn distribute_skill_variant(
    content_hash: &str,
    source: &Path,
    targets: &[DistributionTarget],
    mode: DistributionMode,
) -> Result<DistributionReport> {
    if !source.join("SKILL.md").exists() {
        return Err(anyhow!("Source skill is missing SKILL.md"));
    }

    let source_directory = source
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .ok_or_else(|| anyhow!("Source path has no directory name"))?;

    let backup_dir = distribution_backup_dir()?;
    let mut undos: Vec<Undo> = Vec::new();
    let mut report = DistributionReport {
        written: Vec::new(),
        skipped: Vec::new(),
        kept: Vec::new(),
        backup_dir: backup_dir.clone(),
    };

    for (index, target) in targets.iter().enumerate() {
        let outcome = (|| -> Result<()> {
            let directory = match target.directory.as_deref() {
                Some(raw) => sanitize_directory_name(raw)?,
                None => source_directory.clone(),
            };
            let dir = location_dir(&target.location)?;
            let destination = dir.join(&directory);

            if destination.exists() || is_symlink(&destination) {
                let same = SkillService::compute_dir_hash(&destination)
                    .map(|hash| hash == content_hash)
                    .unwrap_or(false);
                if same {
                    report.skipped.push(destination);
                    return Ok(());
                }
                if matches!(target.resolution, ConflictResolution::KeepDestination) {
                    report.kept.push(destination);
                    return Ok(());
                }

                // 覆盖前备份；符号链接只替换链接本身，不动其外部目标
                if is_symlink(&destination) {
                    remove_path(&destination)?;
                    undos.push(Undo::Created(destination.clone()));
                } else {
                    let backup = backup_dir.join(format!("{index}-{directory}"));
                    copy_dir(&destination, &backup)
                        .with_context(|| format!("backup {}", destination.display()))?;
                    remove_path(&destination)?;
                    undos.push(Undo::Replaced {
                        path: destination.clone(),
                        backup,
                    });
                }
            } else {
                fs::create_dir_all(&dir)?;
                undos.push(Undo::Created(destination.clone()));
            }

            match mode {
                DistributionMode::Copy => copy_dir(source, &destination)?,
                DistributionMode::Link => create_link(source, &destination)?,
            }
            report.written.push(destination);
            Ok(())
        })();

        if let Err(error) = outcome {
            rollback(&undos);
            return Err(error);
        }
    }

    Ok(report)
}
