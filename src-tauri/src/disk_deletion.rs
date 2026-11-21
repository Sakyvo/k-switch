//! 磁盘删除
//!
//! 「彻底删除」直接作用于磁盘实体：删除一个变体即删除它在所有应用中的全部实例，
//! 不论由 Lite、外部软件还是用户手写创建。删除前备份，跨应用原子执行，任一步失败全部回滚。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};

use crate::app_config::AppType;
use crate::config::{atomic_write, get_app_config_dir};
use crate::database::Database;
use crate::discovery::{discover_mcp, discover_skills};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletionReport {
    /// 实际移除的磁盘实例
    pub removed: Vec<PathBuf>,
    /// 本次删除的备份目录
    pub backup_dir: PathBuf,
}

fn deletion_backup_root() -> Result<PathBuf> {
    let dir = get_app_config_dir().join("deletion-backups");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// 为一次删除事务准备独立备份目录
fn new_backup_dir(label: &str) -> Result<PathBuf> {
    let root = deletion_backup_root()?;
    for attempt in 0..1000 {
        let candidate = root.join(format!("{label}-{attempt}"));
        if !candidate.exists() {
            fs::create_dir_all(&candidate)?;
            return Ok(candidate);
        }
    }
    Err(anyhow!("Failed to allocate a deletion backup directory"))
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|meta| meta.file_type().is_symlink())
        .unwrap_or(false)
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

fn remove_path(path: &Path) -> Result<()> {
    if is_symlink(path) {
        // 只删链接本身，绝不触碰外部目标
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

/// 一个已备份的实例，失败时据此还原
enum RestorePoint {
    /// 实体目录：备份副本在 backup_path
    Directory { original: PathBuf, backup: PathBuf },
    /// 符号链接：只需重建指向 target 的链接
    Link { original: PathBuf, target: PathBuf },
    /// 配置文件：备份整份原文件
    File { original: PathBuf, backup: PathBuf },
}

fn restore_all(points: &[RestorePoint]) {
    for point in points {
        let outcome = match point {
            RestorePoint::Directory { original, backup } => {
                let _ = remove_path(original);
                copy_dir(backup, original)
            }
            RestorePoint::Link { original, target } => {
                let _ = remove_path(original);
                recreate_link(target, original)
            }
            RestorePoint::File { original, backup } => {
                fs::copy(backup, original).map(|_| ()).map_err(Into::into)
            }
        };
        if let Err(error) = outcome {
            log::error!("Failed to restore a deleted disk instance: {error}");
        }
    }
}

#[cfg(windows)]
fn recreate_link(target: &Path, link: &Path) -> Result<()> {
    std::os::windows::fs::symlink_dir(target, link)?;
    Ok(())
}

#[cfg(not(windows))]
fn recreate_link(target: &Path, link: &Path) -> Result<()> {
    std::os::unix::fs::symlink(target, link)?;
    Ok(())
}

fn ensure_matches(expected: &[PathBuf], actual: &[PathBuf]) -> Result<()> {
    let mut expected_sorted: Vec<&PathBuf> = expected.iter().collect();
    let mut actual_sorted: Vec<&PathBuf> = actual.iter().collect();
    expected_sorted.sort();
    actual_sorted.sort();
    if expected_sorted != actual_sorted {
        return Err(anyhow!(
            "Disk changed since the list was read; refresh and retry"
        ));
    }
    Ok(())
}

/// 删除一个 Skill 变体在磁盘上的全部实例
pub fn delete_skill_variant(
    db: &Arc<Database>,
    content_hash: &str,
    expected_paths: &[PathBuf],
) -> Result<DeletionReport> {
    let instances: Vec<_> = discover_skills()?
        .into_iter()
        .filter(|item| item.content_hash == content_hash)
        .collect();
    let actual: Vec<PathBuf> = instances.iter().map(|item| item.path.clone()).collect();
    ensure_matches(expected_paths, &actual)?;

    let backup_dir = new_backup_dir(&format!(
        "skill-{}",
        &content_hash[..8.min(content_hash.len())]
    ))?;
    let mut restore: Vec<RestorePoint> = Vec::new();
    let mut removed: Vec<PathBuf> = Vec::new();
    let mut directories: Vec<String> = Vec::new();

    for (index, instance) in instances.iter().enumerate() {
        let outcome = (|| -> Result<()> {
            if instance.is_symlink {
                let target = instance
                    .link_target
                    .clone()
                    .ok_or_else(|| anyhow!("Symlink without a resolvable target"))?;
                remove_path(&instance.path)?;
                restore.push(RestorePoint::Link {
                    original: instance.path.clone(),
                    target,
                });
            } else {
                let backup = backup_dir.join(format!("{index}-{}", instance.directory));
                copy_dir(&instance.path, &backup)
                    .with_context(|| format!("backup {}", instance.path.display()))?;
                remove_path(&instance.path)?;
                restore.push(RestorePoint::Directory {
                    original: instance.path.clone(),
                    backup,
                });
            }
            Ok(())
        })();

        if let Err(error) = outcome {
            restore_all(&restore);
            return Err(error);
        }
        removed.push(instance.path.clone());
        directories.push(instance.directory.clone());
    }

    clear_skill_metadata(db, &directories);

    Ok(DeletionReport {
        removed,
        backup_dir,
    })
}

fn clear_skill_metadata(db: &Arc<Database>, directories: &[String]) {
    let Ok(records) = db.get_all_installed_skills() else {
        return;
    };
    for (id, record) in records {
        if directories.contains(&record.directory) {
            if let Err(error) = db.delete_skill(&id) {
                log::warn!("Failed to clear skill metadata for {id}: {error}");
            }
        }
    }
}

/// 删除一个 MCP 变体在磁盘上的全部实例；只移除该服务器条目，不改动文件其余内容
pub fn delete_mcp_variant(
    db: &Arc<Database>,
    name: &str,
    content_hash: &str,
    expected: &[(AppType, PathBuf)],
) -> Result<DeletionReport> {
    let instances: Vec<_> = discover_mcp()?
        .into_iter()
        .filter(|item| item.name == name && item.content_hash == content_hash)
        .collect();

    let actual: Vec<PathBuf> = instances
        .iter()
        .map(|item| item.config_path.clone())
        .collect();
    let expected_paths: Vec<PathBuf> = expected.iter().map(|(_, path)| path.clone()).collect();
    ensure_matches(&expected_paths, &actual)?;

    let backup_dir = new_backup_dir(&format!("mcp-{name}"))?;
    let mut restore: Vec<RestorePoint> = Vec::new();
    let mut removed: Vec<PathBuf> = Vec::new();

    for (index, instance) in instances.iter().enumerate() {
        let outcome = (|| -> Result<()> {
            let backup = backup_dir.join(format!(
                "{index}-{}",
                instance
                    .config_path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "config".to_string())
            ));
            fs::copy(&instance.config_path, &backup)
                .with_context(|| format!("backup {}", instance.config_path.display()))?;
            restore.push(RestorePoint::File {
                original: instance.config_path.clone(),
                backup,
            });
            remove_mcp_entry(&instance.app, &instance.config_path, name)
        })();

        if let Err(error) = outcome {
            restore_all(&restore);
            return Err(error);
        }
        removed.push(instance.config_path.clone());
    }

    clear_mcp_metadata(db, name);

    Ok(DeletionReport {
        removed,
        backup_dir,
    })
}

fn clear_mcp_metadata(db: &Arc<Database>, name: &str) {
    let Ok(records) = db.get_all_mcp_servers() else {
        return;
    };
    for (id, record) in records {
        if record.name == name {
            if let Err(error) = db.delete_mcp_server(&id) {
                log::warn!("Failed to clear mcp metadata for {id}: {error}");
            }
        }
    }
}

/// 只移除指定服务器条目，保留文件中的其它内容
fn remove_mcp_entry(app: &AppType, path: &Path, name: &str) -> Result<()> {
    match app {
        AppType::Codex => {
            let text = fs::read_to_string(path)?;
            let mut doc = text.parse::<toml_edit::DocumentMut>()?;
            if let Some(table) = doc.get_mut("mcp_servers").and_then(|v| v.as_table_mut()) {
                table.remove(name);
            }
            atomic_write(path, doc.to_string().as_bytes())?;
            Ok(())
        }
        AppType::Hermes => {
            let text = fs::read_to_string(path)?;
            let mut value: serde_yaml::Value = serde_yaml::from_str(&text)?;
            if let Some(map) = value.get_mut("mcpServers").and_then(|v| v.as_mapping_mut()) {
                map.remove(serde_yaml::Value::String(name.to_string()));
            }
            atomic_write(path, serde_yaml::to_string(&value)?.as_bytes())?;
            Ok(())
        }
        AppType::OpenClaw => Err(anyhow!("OpenClaw does not participate in MCP discovery")),
        _ => {
            let key = if matches!(app, AppType::OpenCode) {
                "mcp"
            } else {
                "mcpServers"
            };
            let text = fs::read_to_string(path)?;
            let mut value: serde_json::Value = serde_json::from_str(&text)?;
            if let Some(map) = value.get_mut(key).and_then(|v| v.as_object_mut()) {
                map.remove(name);
            }
            atomic_write(path, serde_json::to_string_pretty(&value)?.as_bytes())?;
            Ok(())
        }
    }
}

/// 从单个位置移除一个 Skill 实例（per-app 开关关闭时使用）
///
/// 与「彻底删除」不同，它只处理明确指定的那一个磁盘实例；符号链接同样只删链接。
pub fn delete_skill_instance(db: &Arc<Database>, path: &Path) -> Result<DeletionReport> {
    let instance = discover_skills()?
        .into_iter()
        .find(|item| item.path == path)
        .ok_or_else(|| anyhow!("Disk changed since the list was read; refresh and retry"))?;

    let backup_dir = new_backup_dir(&format!("instance-{}", instance.directory))?;
    if instance.is_symlink {
        remove_path(&instance.path)?;
    } else {
        let backup = backup_dir.join(&instance.directory);
        copy_dir(&instance.path, &backup)
            .with_context(|| format!("backup {}", instance.path.display()))?;
        remove_path(&instance.path)?;
    }

    // 该目录在别处仍有实例时保留元数据
    let still_present = discover_skills()?
        .into_iter()
        .any(|item| item.directory == instance.directory);
    if !still_present {
        clear_skill_metadata(db, std::slice::from_ref(&instance.directory));
    }

    Ok(DeletionReport {
        removed: vec![instance.path],
        backup_dir,
    })
}
