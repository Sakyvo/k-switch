//! K Switch 独立发行版的身份常量与一次性数据目录搬迁。
//!
//! 除明确保留的两个例外（代理默认端口、Claude Desktop profile UUID）外，
//! 全部身份标识在此处收口；新增身份标识只许加在本文件。

use std::path::{Path, PathBuf};

use crate::error::AppError;

pub const PRODUCT_NAME: &str = "K Switch";
pub const APP_CONFIG_DIR_NAME: &str = ".k-switch";
pub const DATABASE_FILENAME: &str = "k-switch.db";
pub const DEEP_LINK_SCHEME: &str = "k-switch";
pub const DEEP_LINK_SCHEME_PREFIX: &str = "k-switch://";
pub const DEFAULT_PROXY_PORT: u16 = 15731;
pub const DEFAULT_WEBDAV_ROOT: &str = "k-switch-sync";
pub const CODEX_MODEL_CATALOG_FILENAME: &str = "k-switch-model-catalog.json";
pub const LOG_FILE_STEM: &str = "k-switch";
pub const TRAY_ID: &str = "k-switch";
pub const THEME_STORAGE_KEY: &str = "k-switch-theme";
pub const CLAUDE_DESKTOP_PROFILE_ID: &str = "00000000-0000-4000-8000-000000157310";

/// 更名前（CC Switch Lite）的数据目录名，用于一次性搬迁检测
pub const LEGACY_APP_CONFIG_DIR_NAME: &str = ".cc-switch-lite";

/// 搬迁的检查结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelocationOutcome {
    /// 无需搬迁（旧目录不存在，或新目录已存在且有内容）
    Noop,
    /// 已把旧目录原地重命名为新目录
    Moved { from: PathBuf, to: PathBuf },
    /// 新旧两目录并存且新目录非空，需要用户选择其一
    NeedsUserChoice { legacy: PathBuf, new_dir: PathBuf },
}

/// 检测并执行一次性数据目录搬迁（更名 ≤ ADR 0007）。
///
/// 规则：
/// - 旧目录不存在 → Noop；
/// - 新目录不存在 → 原地重命名（Moved）；
/// - 新目录存在但为空（例如此前启动只为建日志目录留下的空壳）→ 视为缺失，重命名替换；
/// - 新旧并存且新目录非空 → NeedsUserChoice，不改动任何内容。
pub fn relocate_legacy_config_dir(home: &Path) -> Result<RelocationOutcome, AppError> {
    let legacy = home.join(LEGACY_APP_CONFIG_DIR_NAME);
    let new_dir = home.join(APP_CONFIG_DIR_NAME);

    if !legacy.is_dir() {
        return Ok(RelocationOutcome::Noop);
    }

    if !new_dir.exists() {
        std::fs::rename(&legacy, &new_dir).map_err(|e| AppError::io(&new_dir, e))?;
        return Ok(RelocationOutcome::Moved {
            from: legacy,
            to: new_dir,
        });
    }

    if dir_is_empty(&new_dir)? {
        // 空壳新目录：移除后重命名（空目录删除不丢数据）
        std::fs::remove_dir(&new_dir).map_err(|e| AppError::io(&new_dir, e))?;
        std::fs::rename(&legacy, &new_dir).map_err(|e| AppError::io(&new_dir, e))?;
        return Ok(RelocationOutcome::Moved {
            from: legacy,
            to: new_dir,
        });
    }

    Ok(RelocationOutcome::NeedsUserChoice { legacy, new_dir })
}

/// 用户在 NeedsUserChoice 场景下做出选择后执行。
///
/// - `use_legacy = true`：把新目录重命名为 `<新目录>.replaced-backup-<时间戳>`（不删除，
///   以防有误判数据），再把旧目录重命名为新目录名。
/// - `use_legacy = false`：保持现状（两个目录都不动）。
pub fn resolve_relocation_choice(home: &Path, use_legacy: bool) -> Result<(), AppError> {
    if !use_legacy {
        return Ok(());
    }

    let legacy = home.join(LEGACY_APP_CONFIG_DIR_NAME);
    let new_dir = home.join(APP_CONFIG_DIR_NAME);

    if new_dir.exists() {
        let mut aside = home.join(format!(
            "{}.replaced-backup-{}",
            APP_CONFIG_DIR_NAME,
            timestamp_suffix()
        ));
        let mut counter = 1u32;
        while aside.exists() {
            aside = home.join(format!(
                "{}.replaced-backup-{}-{counter}",
                APP_CONFIG_DIR_NAME,
                timestamp_suffix()
            ));
            counter += 1;
        }
        std::fs::rename(&new_dir, &aside).map_err(|e| AppError::io(&aside, e))?;
    }

    std::fs::rename(&legacy, &new_dir).map_err(|e| AppError::io(&new_dir, e))?;
    Ok(())
}

fn dir_is_empty(dir: &Path) -> Result<bool, AppError> {
    let mut entries = std::fs::read_dir(dir).map_err(|e| AppError::io(dir, e))?;
    Ok(entries.next().is_none())
}

fn timestamp_suffix() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_constants_use_k_switch_namespace() {
        assert_eq!(PRODUCT_NAME, "K Switch");
        assert_eq!(APP_CONFIG_DIR_NAME, ".k-switch");
        assert_eq!(DATABASE_FILENAME, "k-switch.db");
        assert_eq!(DEEP_LINK_SCHEME, "k-switch");
        assert_eq!(DEEP_LINK_SCHEME_PREFIX, "k-switch://");
        assert_eq!(DEFAULT_WEBDAV_ROOT, "k-switch-sync");
        assert_eq!(CODEX_MODEL_CATALOG_FILENAME, "k-switch-model-catalog.json");
        assert_eq!(LOG_FILE_STEM, "k-switch");
        assert_eq!(TRAY_ID, "k-switch");
        assert_eq!(THEME_STORAGE_KEY, "k-switch-theme");
    }

    #[test]
    fn identity_exceptions_keep_legacy_values() {
        // ADR 0007 例外保留项
        assert_eq!(DEFAULT_PROXY_PORT, 15731);
        assert_eq!(
            CLAUDE_DESKTOP_PROFILE_ID,
            "00000000-0000-4000-8000-000000157310"
        );
    }

    #[test]
    fn relocation_noop_when_legacy_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let outcome = relocate_legacy_config_dir(tmp.path()).unwrap();
        assert_eq!(outcome, RelocationOutcome::Noop);
        assert!(!tmp.path().join(APP_CONFIG_DIR_NAME).exists());
    }

    #[test]
    fn relocation_moves_legacy_when_new_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join(LEGACY_APP_CONFIG_DIR_NAME);
        std::fs::create_dir_all(legacy.join("nested")).unwrap();
        std::fs::write(legacy.join("nested").join("k-switch.db"), b"data").unwrap();

        let outcome = relocate_legacy_config_dir(tmp.path()).unwrap();

        let new_dir = tmp.path().join(APP_CONFIG_DIR_NAME);
        assert_eq!(
            outcome,
            RelocationOutcome::Moved {
                from: legacy.clone(),
                to: new_dir.clone()
            }
        );
        assert!(!legacy.exists());
        assert_eq!(
            std::fs::read(new_dir.join("nested").join("k-switch.db")).unwrap(),
            b"data"
        );
    }

    #[test]
    fn relocation_treats_empty_new_dir_as_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join(LEGACY_APP_CONFIG_DIR_NAME);
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("k-switch.db"), b"data").unwrap();
        std::fs::create_dir_all(tmp.path().join(APP_CONFIG_DIR_NAME)).unwrap();

        let outcome = relocate_legacy_config_dir(tmp.path()).unwrap();

        let new_dir = tmp.path().join(APP_CONFIG_DIR_NAME);
        assert!(matches!(outcome, RelocationOutcome::Moved { .. }));
        assert_eq!(std::fs::read(new_dir.join("k-switch.db")).unwrap(), b"data");
    }

    #[test]
    fn relocation_asks_when_both_dirs_hold_content() {
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join(LEGACY_APP_CONFIG_DIR_NAME);
        let new_dir = tmp.path().join(APP_CONFIG_DIR_NAME);
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("a.txt"), b"old").unwrap();
        std::fs::create_dir_all(&new_dir).unwrap();
        std::fs::write(new_dir.join("b.txt"), b"new").unwrap();

        let outcome = relocate_legacy_config_dir(tmp.path()).unwrap();

        assert_eq!(
            outcome,
            RelocationOutcome::NeedsUserChoice {
                legacy: legacy.clone(),
                new_dir: new_dir.clone()
            }
        );
        // 两目录原样保留
        assert_eq!(std::fs::read(legacy.join("a.txt")).unwrap(), b"old");
        assert_eq!(std::fs::read(new_dir.join("b.txt")).unwrap(), b"new");
    }

    #[test]
    fn resolve_choice_keep_new_leaves_everything() {
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join(LEGACY_APP_CONFIG_DIR_NAME);
        let new_dir = tmp.path().join(APP_CONFIG_DIR_NAME);
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("a.txt"), b"old").unwrap();
        std::fs::create_dir_all(&new_dir).unwrap();
        std::fs::write(new_dir.join("b.txt"), b"new").unwrap();

        resolve_relocation_choice(tmp.path(), false).unwrap();

        assert!(legacy.join("a.txt").exists());
        assert!(new_dir.join("b.txt").exists());
    }

    #[test]
    fn resolve_choice_use_legacy_replaces_new_with_backup() {
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join(LEGACY_APP_CONFIG_DIR_NAME);
        let new_dir = tmp.path().join(APP_CONFIG_DIR_NAME);
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("a.txt"), b"old").unwrap();
        std::fs::create_dir_all(&new_dir).unwrap();
        std::fs::write(new_dir.join("b.txt"), b"new").unwrap();

        resolve_relocation_choice(tmp.path(), true).unwrap();

        assert!(!legacy.exists());
        assert_eq!(std::fs::read(new_dir.join("a.txt")).unwrap(), b"old");
        // 原新目录被挪到备份名而非删除
        let backup = std::fs::read_dir(tmp.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| {
                e.file_name()
                    .to_string_lossy()
                    .contains(".replaced-backup-")
            })
            .expect("backup dir");
        assert_eq!(std::fs::read(backup.path().join("b.txt")).unwrap(), b"new");
    }
}
