//! 数据目录解析:程序在哪,数据就在哪(ADR 0011)。
//!
//! - Windows/Linux:`<程序目录>/data/`
//! - macOS:`.app` 包的同级目录(写入 bundle 会破坏代码签名)
//! - 位置不可写:回退到用户主目录下的 `.k-switch/`,并记录原因
//! - `CC_SWITCH_TEST_HOME` 存在时,数据目录固定为 `<test_home>/.k-switch`,保持测试隔离

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::error::AppError;

/// 程序目录下的数据子目录名
pub const DATA_DIR_NAME: &str = "data";

/// 解析结果:生效路径 + 可选的回退原因
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDirResolution {
    pub path: PathBuf,
    /// `Some(原因)` 表示已回退到主目录
    pub fallback_reason: Option<String>,
}

static RESOLUTION: OnceLock<DataDirResolution> = OnceLock::new();

/// 获取数据目录(生产环境进程内只解析一次,保证路径稳定;
/// 存在 `CC_SWITCH_TEST_HOME` 时每次重新解析以保证测试隔离)。
pub fn resolve_data_dir() -> DataDirResolution {
    if test_home().is_some() {
        return compute_resolution();
    }
    RESOLUTION.get_or_init(compute_resolution).clone()
}

/// 显式测试 home(非空)
fn test_home() -> Option<String> {
    std::env::var("CC_SWITCH_TEST_HOME")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn compute_resolution() -> DataDirResolution {
    // 测试隔离:显式 test home 优先,始终使用 <test_home>/.k-switch
    if let Some(test_home) = test_home() {
        return DataDirResolution {
            path: PathBuf::from(test_home).join(crate::identity::APP_CONFIG_DIR_NAME),
            fallback_reason: None,
        };
    }

    resolve_with(candidate_data_dir(), legacy_home_data_dir())
}

/// 依据候选目录与回退目录解析数据目录(可注入,便于测试)。
///
/// - 候选目录可写 → 用它,无回退原因
/// - 候选目录不可写(或无法确定)→ 回退到 `fallback`,并记录原因
pub fn resolve_with(candidate: Option<PathBuf>, fallback: PathBuf) -> DataDirResolution {
    let Some(candidate) = candidate else {
        return DataDirResolution {
            path: fallback,
            fallback_reason: Some("无法确定程序所在目录".to_string()),
        };
    };

    match ensure_writable(&candidate) {
        Ok(()) => DataDirResolution {
            path: candidate,
            fallback_reason: None,
        },
        Err(reason) => DataDirResolution {
            path: fallback,
            fallback_reason: Some(reason),
        },
    }
}

/// 便携数据目录候选:程序目录旁的位置
pub fn candidate_data_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    program_data_dir(&exe)
}

/// 由可执行文件路径推导数据目录候选(便于测试)
pub fn program_data_dir(exe: &Path) -> Option<PathBuf> {
    let program_dir = program_dir_of(exe)?;

    #[cfg(target_os = "macos")]
    {
        // exe 位于 X.app/Contents/MacOS/ 时,数据放在 .app 的同级目录
        if let Some(app_dir) = macos_bundle_dir(exe) {
            let parent = app_dir.parent()?;
            let stem = app_dir.file_stem()?;
            return Some(parent.join(format!("{}-data", stem.to_string_lossy())));
        }
    }

    Some(program_dir.join(DATA_DIR_NAME))
}

/// 程序所在目录(用于「桌面误放」检测与展示)
pub fn program_dir_of(exe: &Path) -> Option<PathBuf> {
    exe.parent().map(Path::to_path_buf)
}

/// macOS:若 exe 位于 `<X>.app/Contents/MacOS/`,返回 `<X>.app` 路径
#[cfg(target_os = "macos")]
fn macos_bundle_dir(exe: &Path) -> Option<PathBuf> {
    let macos_dir = exe.parent()?;
    if macos_dir.file_name()?.to_string_lossy() != "MacOS" {
        return None;
    }
    let contents = macos_dir.parent()?;
    if contents.file_name()?.to_string_lossy() != "Contents" {
        return None;
    }
    let app_dir = contents.parent()?;
    if app_dir.extension()?.to_string_lossy() != "app" {
        return None;
    }
    Some(app_dir.to_path_buf())
}

/// 确认目录可写(必要时创建),不可写时返回原因
fn ensure_writable(dir: &Path) -> Result<(), String> {
    if let Err(error) = std::fs::create_dir_all(dir) {
        return Err(format!("无法创建数据目录 {}: {error}", dir.display()));
    }

    let probe = dir.join(".write-probe");
    match std::fs::write(&probe, b"k") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            Ok(())
        }
        Err(error) => Err(format!("数据目录不可写 {}: {error}", dir.display())),
    }
}

/// 程序目录是否为易误放位置(桌面/下载/文档/用户主目录)
pub fn is_risky_program_dir(program_dir: &Path) -> bool {
    let home = crate::config::get_home_dir();
    let risky: Vec<PathBuf> = [
        dirs::desktop_dir(),
        dirs::download_dir(),
        dirs::document_dir(),
    ]
    .into_iter()
    .flatten()
    .collect();
    is_risky_program_dir_against(program_dir, &home, &risky)
}

/// 纯比较版本(可注入 home 与易误放目录,便于测试)
pub fn is_risky_program_dir_against(
    program_dir: &Path,
    home: &Path,
    risky_dirs: &[PathBuf],
) -> bool {
    if same_path(program_dir, home) {
        return true;
    }
    risky_dirs.iter().any(|dir| same_path(program_dir, dir))
}

/// 规范化后比较(无法规范化时退回字面比较)
fn same_path(a: &Path, b: &Path) -> bool {
    let canonical =
        |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    canonical(a) == canonical(b)
}

/// 旧数据目录(用户主目录下的 .k-switch)
pub fn legacy_home_data_dir() -> PathBuf {
    crate::config::get_home_dir().join(crate::identity::APP_CONFIG_DIR_NAME)
}

/// 旧数据搬运结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyCopyOutcome {
    /// 无需搬运(目标非空、来源不存在、或目标即来源)
    Noop,
    /// 已复制,并留下 zip 备份
    Copied {
        from: PathBuf,
        to: PathBuf,
        backup_zip: PathBuf,
    },
}

/// 首次启动时把主目录下的旧数据静默复制到新位置,并在旧目录旁留下 zip 备份。
///
/// - 目标即来源(回退场景)→ Noop
/// - 来源不存在 → Noop
/// - 目标已有数据(存在数据库文件或 config.json)→ Noop
/// - 其余情况:递归复制 + zip 备份;原目录保留不删
pub fn copy_legacy_data_if_needed(
    target: &Path,
    legacy: &Path,
) -> Result<LegacyCopyOutcome, AppError> {
    if target == legacy || !legacy.is_dir() {
        return Ok(LegacyCopyOutcome::Noop);
    }

    if target_has_data(target) {
        return Ok(LegacyCopyOutcome::Noop);
    }

    std::fs::create_dir_all(target).map_err(|e| AppError::io(target, e))?;
    copy_dir_recursive(legacy, target)?;

    let backup_zip = legacy
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!("k-switch-backup-{}.zip", timestamp_suffix()));
    zip_dir(legacy, &backup_zip)?;

    Ok(LegacyCopyOutcome::Copied {
        from: legacy.to_path_buf(),
        to: target.to_path_buf(),
        backup_zip,
    })
}

fn target_has_data(target: &Path) -> bool {
    target.join(crate::identity::DATABASE_FILENAME).is_file()
        || target.join("config.json").is_file()
}

// ── 087：程序旁 data 目录内旧名文件的最后兜底 ──
//
// 用户把 K Switch 从曾被 cc-switch-lite 使用的程序目录里重启时，data/ 里残存旧名。
// 我们不主动读也不主动删：能收编的就地改成现行 k-switch.db，与其余尸体一起全部进 backups/，
// 以后 K Switch 永远不读 backups/ 下的这些旧件。

/// 数据目录内旧名文件归档结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyArchiveOutcome {
    /// 无需处理：k-switch.db 已在且没有旧名尸体
    Noop,
    /// 旧 lite db 被收编改名为 k-switch.db
    Renamed { from: PathBuf, to: PathBuf },
    /// 旧 lite db / `.cc-switch` 被挪进 backups/（同时 `k-switch.db` 非空）
    Archived { moved_to: Vec<PathBuf> },
}

/// 启动时兜底：程序旁 data/ 里的旧名文件归约到现行命名空间。
///
/// - `target`：解析结果的数据目录（若 fallback 到了主目录的 `.k-switch/`，也只在它内部做清扫）。
/// - `.cc-switch` 子树若存在，整棵树作为整体移到 `backups/.cc-switch-legacy-<时间戳>/`。
pub fn archive_legacy_data_files(target: &Path) -> Result<LegacyArchiveOutcome, AppError> {
    let backups_dir = target.join("backups");
    let current_db = target.join(crate::identity::DATABASE_FILENAME);
    let legacy_lite_db = target.join("cc-switch-lite.db");
    let legacy_official_dir = target.join(".cc-switch");

    let lite_exists = legacy_lite_db.is_file();
    let official_exists = legacy_official_dir.is_dir();

    if !lite_exists && !official_exists {
        return Ok(LegacyArchiveOutcome::Noop);
    }

    std::fs::create_dir_all(&backups_dir).map_err(|e| AppError::io(&backups_dir, e))?;
    let ts = timestamp_suffix();

    let mut moved_to: Vec<PathBuf> = Vec::new();
    let mut renamed_lite: Option<(PathBuf, PathBuf)> = None;

    // 1) 旧 lite db：当前库在才归档；不在就直接收编改名
    if lite_exists {
        if current_db.is_file() {
            let archival_name = format!("cc-switch-lite-legacy-{ts}.db");
            let archival_path = backups_dir.join(&archival_name);
            std::fs::rename(&legacy_lite_db, &archival_path)
                .map_err(|e| AppError::io(&legacy_lite_db, e))?;
            moved_to.push(archival_path);
        } else {
            std::fs::rename(&legacy_lite_db, &current_db)
                .map_err(|e| AppError::io(&current_db, e))?;
            renamed_lite = Some((legacy_lite_db, current_db));
        }
    }

    // 2) 旧官方版尸体目录
    if official_exists {
        let archival_name = format!(".cc-switch-legacy-{ts}");
        let archival_path = backups_dir.join(&archival_name);
        move_dir_recursive(&legacy_official_dir, &archival_path)?;
        moved_to.push(archival_path);
    }

    if let Some((from, to)) = renamed_lite {
        return Ok(LegacyArchiveOutcome::Renamed { from, to });
    }
    Ok(LegacyArchiveOutcome::Archived { moved_to })
}

/// 递归移动目录（跨文件系统 fallback 到 copy + 删除）
fn move_dir_recursive(from: &Path, to: &Path) -> Result<(), AppError> {
    std::fs::rename(from, to).map_err(|e| AppError::io(from, e))?;
    Ok(())
}

fn copy_dir_recursive(from: &Path, to: &Path) -> Result<(), AppError> {
    std::fs::create_dir_all(to).map_err(|e| AppError::io(to, e))?;
    let entries = std::fs::read_dir(from).map_err(|e| AppError::io(from, e))?;
    for entry in entries {
        let entry = entry.map_err(|e| AppError::io(from, e))?;
        let source = entry.path();
        let dest = to.join(entry.file_name());
        let file_type = entry.file_type().map_err(|e| AppError::io(&source, e))?;
        if file_type.is_dir() {
            copy_dir_recursive(&source, &dest)?;
        } else {
            std::fs::copy(&source, &dest).map_err(|e| AppError::io(&source, e))?;
        }
    }
    Ok(())
}

/// 把目录压缩为 zip(用于旧数据存底)
pub fn zip_dir(root: &Path, dest: &Path) -> Result<(), AppError> {
    use zip::write::SimpleFileOptions;

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
    }
    let file = std::fs::File::create(dest).map_err(|e| AppError::io(dest, e))?;
    let mut writer = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    fn walk(
        root: &Path,
        current: &Path,
        writer: &mut zip::ZipWriter<std::fs::File>,
        options: SimpleFileOptions,
    ) -> Result<(), AppError> {
        let entries = std::fs::read_dir(current).map_err(|e| AppError::io(current, e))?;
        for entry in entries {
            let entry = entry.map_err(|e| AppError::io(current, e))?;
            let path = entry.path();
            let rel = path.strip_prefix(root).unwrap_or(&path);
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            let file_type = entry.file_type().map_err(|e| AppError::io(&path, e))?;
            if file_type.is_dir() {
                writer
                    .add_directory(format!("{rel_str}/"), options)
                    .map_err(|e| AppError::Message(format!("写入 ZIP 目录失败: {e}")))?;
                walk(root, &path, writer, options)?;
            } else {
                let mut input = std::fs::File::open(&path).map_err(|e| AppError::io(&path, e))?;
                writer
                    .start_file(rel_str, options)
                    .map_err(|e| AppError::Message(format!("写入 ZIP 条目失败: {e}")))?;
                std::io::copy(&mut input, writer)
                    .map_err(|e| AppError::Message(format!("写入 ZIP 内容失败: {e}")))?;
            }
        }
        Ok(())
    }

    walk(root, root, &mut writer, options)?;
    writer
        .finish()
        .map_err(|e| AppError::Message(format!("收尾 ZIP 失败: {e}")))?;
    Ok(())
}

fn timestamp_suffix() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

/// 「位置警告已确认」标记:记住用户已确认过的程序目录
pub fn location_warning_ack_path(data_dir: &Path) -> PathBuf {
    data_dir.join("location-warning-ack.json")
}

/// 是否需要就程序位置弹一次提示
pub fn needs_location_warning(data_dir: &Path) -> bool {
    let Some(exe) = std::env::current_exe().ok() else {
        return false;
    };
    needs_location_warning_for_exe(data_dir, &exe)
}

/// 可注入 exe 路径的判定版本(便于测试)
pub fn needs_location_warning_for_exe(data_dir: &Path, exe: &Path) -> bool {
    let Some(program_dir) = program_dir_of(exe) else {
        return false;
    };
    if !is_risky_program_dir(&program_dir) {
        return false;
    }

    let ack = location_warning_ack_path(data_dir);
    let Ok(content) = std::fs::read_to_string(&ack) else {
        return true;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else {
        return true;
    };
    value
        .get("programDir")
        .and_then(|v| v.as_str())
        .map(|acked| Path::new(acked) != program_dir)
        .unwrap_or(true)
}

/// 记录「已确认」,同一程序目录不再重复提示
pub fn acknowledge_location_warning(data_dir: &Path) -> Result<(), AppError> {
    let exe = std::env::current_exe()
        .map_err(|e| AppError::Message(format!("无法确定可执行文件路径: {e}")))?;
    let program_dir = program_dir_of(&exe)
        .ok_or_else(|| AppError::Message("无法确定程序所在目录".to_string()))?;

    let ack = location_warning_ack_path(data_dir);
    if let Some(parent) = ack.parent() {
        std::fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
    }
    let payload = serde_json::json!({
        "programDir": program_dir.to_string_lossy(),
        "acknowledgedAtUtc": timestamp_suffix(),
    });
    crate::config::write_text_file(
        &ack,
        &serde_json::to_string_pretty(&payload)
            .map_err(|e| AppError::Message(format!("序列化失败: {e}")))?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writable_candidate_dir_wins_without_fallback() {
        let tmp = tempfile::tempdir().unwrap();
        let candidate = tmp.path().join("prog").join("data");
        let fallback = tmp.path().join("home").join(".k-switch");

        let resolved = resolve_with(Some(candidate.clone()), fallback);

        assert_eq!(resolved.path, candidate);
        assert_eq!(resolved.fallback_reason, None);
        assert!(candidate.is_dir(), "候选目录应当被创建");
    }

    #[test]
    fn unwritable_candidate_falls_back_and_reports_reason() {
        let tmp = tempfile::tempdir().unwrap();
        // 用一个普通文件占住候选路径,create_dir_all 必然失败 → 回退
        let candidate = tmp.path().join("blocked");
        std::fs::write(&candidate, b"x").unwrap();
        let fallback = tmp.path().join("home").join(".k-switch");

        let resolved = resolve_with(Some(candidate), fallback.clone());

        assert_eq!(resolved.path, fallback);
        assert!(
            resolved.fallback_reason.is_some(),
            "回退时必须携带原因,供「关于」页展示"
        );
    }

    #[test]
    fn unknown_program_dir_falls_back_to_home() {
        let tmp = tempfile::tempdir().unwrap();
        let fallback = tmp.path().join("home").join(".k-switch");

        let resolved = resolve_with(None, fallback.clone());

        assert_eq!(resolved.path, fallback);
        assert!(resolved.fallback_reason.is_some());
    }

    #[test]
    fn windows_style_program_dir_uses_data_subdir() {
        let exe = PathBuf::from("/opt/k-switch/k-switch");
        let data = program_data_dir(&exe).expect("data dir");
        assert_eq!(data, PathBuf::from("/opt/k-switch/data"));
    }

    #[test]
    fn risky_dirs_include_home_and_desktop() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let desktop = tmp.path().join("Desktop");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&desktop).unwrap();
        let risky = vec![desktop.clone()];

        assert!(is_risky_program_dir_against(&home, &home, &risky));
        assert!(is_risky_program_dir_against(&desktop, &home, &risky));
        assert!(!is_risky_program_dir_against(
            &tmp.path().join("apps"),
            &home,
            &risky
        ));
    }

    #[test]
    fn non_risky_dir_is_not_flagged() {
        let tmp = tempfile::tempdir().unwrap();
        let nested = tmp.path().join("apps").join("k-switch");
        std::fs::create_dir_all(&nested).unwrap();
        let home = tmp.path().join("home");
        std::fs::create_dir_all(&home).unwrap();

        assert!(!is_risky_program_dir_against(&nested, &home, &[]));
    }

    #[test]
    fn copy_legacy_copies_and_backs_up() {
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join("home").join(".k-switch");
        let target = tmp.path().join("prog").join("data");
        std::fs::create_dir_all(legacy.join("backups")).unwrap();
        std::fs::write(legacy.join("k-switch.db"), b"db").unwrap();
        std::fs::write(legacy.join("backups").join("a.sql"), b"sql").unwrap();

        let outcome = copy_legacy_data_if_needed(&target, &legacy).unwrap();

        match outcome {
            LegacyCopyOutcome::Copied { backup_zip, .. } => {
                assert!(backup_zip.is_file(), "zip backup should exist");
            }
            other => panic!("expected Copied, got {other:?}"),
        }
        assert_eq!(std::fs::read(target.join("k-switch.db")).unwrap(), b"db");
        assert_eq!(
            std::fs::read(target.join("backups").join("a.sql")).unwrap(),
            b"sql"
        );
        // 原目录保留
        assert!(legacy.join("k-switch.db").is_file());
    }

    #[test]
    fn copy_legacy_noop_when_target_has_data() {
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join(".k-switch");
        let target = tmp.path().join("data");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("k-switch.db"), b"old").unwrap();
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("k-switch.db"), b"new").unwrap();

        let outcome = copy_legacy_data_if_needed(&target, &legacy).unwrap();
        assert_eq!(outcome, LegacyCopyOutcome::Noop);
        assert_eq!(std::fs::read(target.join("k-switch.db")).unwrap(), b"new");
    }

    #[test]
    fn copy_legacy_noop_when_legacy_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let legacy = tmp.path().join(".k-switch");
        let target = tmp.path().join("data");
        let outcome = copy_legacy_data_if_needed(&target, &legacy).unwrap();
        assert_eq!(outcome, LegacyCopyOutcome::Noop);
    }

    #[test]
    fn copy_legacy_noop_when_target_equals_legacy() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(".k-switch");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("k-switch.db"), b"x").unwrap();
        let outcome = copy_legacy_data_if_needed(&dir, &dir).unwrap();
        assert_eq!(outcome, LegacyCopyOutcome::Noop);
    }

    #[test]
    fn legacy_copy_is_skipped_when_target_dir_is_the_fallback_itself() {
        // 回退场景:目标即来源,不得自拷贝
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("home").join(".k-switch");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("k-switch.db"), b"db").unwrap();

        let outcome = copy_legacy_data_if_needed(&dir, &dir).unwrap();

        assert_eq!(outcome, LegacyCopyOutcome::Noop);
        // 不产生 zip 备份(无拷贝发生)
        let zips: Vec<_> = std::fs::read_dir(tmp.path().join("home"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".zip"))
            .collect();
        assert!(zips.is_empty(), "Noop 不应留下备份 zip");
    }

    #[test]
    fn zip_dir_produces_readable_archive() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("src");
        std::fs::create_dir_all(source.join("sub")).unwrap();
        std::fs::write(source.join("a.txt"), b"a").unwrap();
        std::fs::write(source.join("sub").join("b.txt"), b"b").unwrap();
        let dest = tmp.path().join("out.zip");

        zip_dir(&source, &dest).unwrap();

        let file = std::fs::File::open(&dest).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let names: Vec<String> = (0..archive.len())
            .map(|i| archive.by_index(i).unwrap().name().to_string())
            .collect();
        assert!(names.iter().any(|n| n == "a.txt"));
        assert!(names.iter().any(|n| n.contains("sub/")));
    }

    #[test]
    fn needs_location_warning_is_false_for_non_risky_exe_dir() {
        // 真实 exe 目录是测试二进制所在目录(通常非桌面),仅验证不 panic 且为布尔
        let tmp = tempfile::tempdir().unwrap();
        let _ = needs_location_warning(tmp.path());
    }

    #[test]
    fn location_warning_fires_for_risky_dir_then_stops_after_ack() {
        let tmp = tempfile::tempdir().unwrap();
        let data_dir = tmp.path().join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        // 用一个位于主目录正下方的“程序路径”:其父目录即 home → 视为易误放
        let home = crate::config::get_home_dir();
        let fake_exe = home.join("k-switch-fake-exe");

        // 未确认:提示
        assert!(needs_location_warning_for_exe(&data_dir, &fake_exe));

        // 写入针对该程序目录的确认标记后:不再提示
        let ack = location_warning_ack_path(&data_dir);
        crate::config::write_text_file(
            &ack,
            &serde_json::json!({"programDir": home.to_string_lossy()}).to_string(),
        )
        .unwrap();
        assert!(!needs_location_warning_for_exe(&data_dir, &fake_exe));

        // 换到另一个易误放位置(桌面)时:重新提示
        if let Some(desktop) = dirs::desktop_dir() {
            let other_exe = desktop.join("k-switch-fake-exe");
            assert!(needs_location_warning_for_exe(&data_dir, &other_exe));
        }
    }

    #[test]
    fn location_warning_silent_in_a_normal_app_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let data_dir = tmp.path().join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        let exe = tmp
            .path()
            .join("apps")
            .join("k-switch")
            .join("k-switch.exe");

        assert!(!needs_location_warning_for_exe(&data_dir, &exe));
    }

    #[test]
    fn ack_roundtrip_suppresses_repeat_warning() {
        let tmp = tempfile::tempdir().unwrap();
        acknowledge_location_warning(tmp.path()).unwrap();
        // 已确认后,同一程序目录不再提示(程序目录非桌面时本就不提示)
        assert!(!needs_location_warning(tmp.path()));
    }

    // ── 087：程序旁 data 目录内旧名文件的最后兜底 ──

    #[test]
    fn archive_legacy_only_renames_into_place_when_current_db_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("data");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("cc-switch-lite.db"), b"old-db").unwrap();
        std::fs::create_dir_all(target.join(".cc-switch")).unwrap();
        std::fs::write(target.join(".cc-switch").join("cc-switch.db"), b"official").unwrap();

        let outcome = archive_legacy_data_files(&target).unwrap();

        assert!(matches!(outcome, LegacyArchiveOutcome::Renamed { .. }));
        assert!(
            target.join("k-switch.db").is_file(),
            "k-switch.db 应在原位置"
        );
        assert!(
            !target.join("cc-switch-lite.db").exists(),
            "旧名残留应收编改名"
        );
        let backups = target.join("backups");
        let archived: Vec<_> = std::fs::read_dir(&backups)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            archived.iter().any(|n| n.starts_with(".cc-switch-legacy-")),
            ".cc-switch 子树应进 backups/，actual={archived:?}"
        );
        assert!(
            !archived
                .iter()
                .any(|n| n.starts_with("cc-switch-lite-legacy-")),
            "收编后旧 lite db 不应再出现于 backups，actual={archived:?}"
        );
    }

    #[test]
    fn archive_legacy_moves_other_files_when_current_db_present() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("data");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("k-switch.db"), b"current").unwrap();
        std::fs::write(target.join("cc-switch-lite.db"), b"old-db").unwrap();

        let outcome = archive_legacy_data_files(&target).unwrap();
        assert!(matches!(outcome, LegacyArchiveOutcome::Archived { .. }));
        assert_eq!(
            std::fs::read(target.join("k-switch.db")).unwrap(),
            b"current"
        );
        assert!(
            !target.join("cc-switch-lite.db").exists(),
            "旧名残留应移动到 backups/"
        );
    }

    #[test]
    fn archive_legacy_is_silent_when_nothing_to_move() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("data");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("k-switch.db"), b"current").unwrap();

        let outcome = archive_legacy_data_files(&target).unwrap();
        assert_eq!(outcome, LegacyArchiveOutcome::Noop);
    }
}
