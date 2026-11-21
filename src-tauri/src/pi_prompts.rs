//! Pi 全局提示词文件的磁盘真相(ADR 0004 语义,pi 专属)。
//!
//! pi 自管 `~/.pi/agent/` 下的三个提示词文件:`AGENTS.md`、`SYSTEM.md`、
//! `APPEND_SYSTEM.md`(拼接到原生提示之后的追加内容)。K Switch 只做只读/写
//! 与监听:不存在即显示「无」,不臆造内容,不为单个提示词维护多份副本。

use std::path::{Path, PathBuf};

use crate::error::AppError;
use crate::prompt_files::{
    read_global_prompt_file, save_global_prompt_file, GlobalPromptFileSnapshot,
};

/// pi 提示词文件的固定集合
pub const PI_PROMPT_FILES: [&str; 3] = ["AGENTS.md", "SYSTEM.md", "APPEND_SYSTEM.md"];

/// pi agent 根目录(`~/.pi/agent`)
pub fn pi_agent_dir() -> PathBuf {
    crate::config::get_home_dir().join(".pi").join("agent")
}

/// 校验文件名属于固定集合
pub fn validate_pi_prompt_file(name: &str) -> Result<(), AppError> {
    if PI_PROMPT_FILES.contains(&name) {
        Ok(())
    } else {
        Err(AppError::Message(format!("未知的 pi 提示词文件: {name}")))
    }
}

/// 在给定 agent 根目录下解析某个提示词文件路径
pub fn pi_prompt_file_path_in(agent_dir: &Path, name: &str) -> Result<PathBuf, AppError> {
    validate_pi_prompt_file(name)?;
    Ok(agent_dir.join(name))
}

/// 解析某个 pi 提示词文件的绝对路径
pub fn pi_prompt_file_path(name: &str) -> Result<PathBuf, AppError> {
    pi_prompt_file_path_in(&pi_agent_dir(), name)
}

/// 读取指定根目录下的 pi 提示词文件
pub fn read_pi_prompt_file_in(
    agent_dir: &Path,
    name: &str,
) -> Result<GlobalPromptFileSnapshot, AppError> {
    read_global_prompt_file(&pi_prompt_file_path_in(agent_dir, name)?)
}

/// 保存指定根目录下的 pi 提示词文件(保留符号链接目标)
pub fn save_pi_prompt_file_in(
    agent_dir: &Path,
    name: &str,
    content: &str,
) -> Result<GlobalPromptFileSnapshot, AppError> {
    save_global_prompt_file(&pi_prompt_file_path_in(agent_dir, name)?, content)
}

/// 读取单个 pi 提示词文件
pub fn read_pi_prompt_file(name: &str) -> Result<GlobalPromptFileSnapshot, AppError> {
    read_pi_prompt_file_in(&pi_agent_dir(), name)
}

/// 保存单个 pi 提示词文件(保留符号链接目标)
pub fn save_pi_prompt_file(
    name: &str,
    content: &str,
) -> Result<GlobalPromptFileSnapshot, AppError> {
    save_pi_prompt_file_in(&pi_agent_dir(), name, content)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn rejects_unknown_file_names() {
        assert!(validate_pi_prompt_file("../etc/passwd").is_err());
        assert!(validate_pi_prompt_file("notes.md").is_err());
        for name in PI_PROMPT_FILES {
            assert!(validate_pi_prompt_file(name).is_ok());
        }
    }

    #[test]
    fn missing_file_reads_as_absent_with_empty_content() {
        let tmp = tempfile::tempdir().unwrap();

        let snapshot = read_pi_prompt_file_in(tmp.path(), "AGENTS.md").expect("read");
        assert!(!snapshot.exists);
        assert_eq!(snapshot.content, "");
        assert!(snapshot.path.ends_with("AGENTS.md"));
    }

    #[test]
    fn save_creates_the_file_and_round_trips_exactly() {
        let tmp = tempfile::tempdir().unwrap();
        let content = "  leading and trailing  \n\n";

        let saved = save_pi_prompt_file_in(tmp.path(), "SYSTEM.md", content).expect("save");
        assert!(saved.exists);
        assert_eq!(saved.content, content);

        let on_disk = fs::read_to_string(tmp.path().join("SYSTEM.md")).expect("read disk");
        assert_eq!(on_disk, content);

        let reread = read_pi_prompt_file_in(tmp.path(), "SYSTEM.md").expect("reread");
        assert_eq!(reread.content, content);
    }

    #[test]
    fn writes_through_a_symlink_without_replacing_it() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("real-agents.md");
        fs::write(&target, "old").expect("seed target");
        let link = tmp.path().join("AGENTS.md");

        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        #[cfg(windows)]
        {
            // Windows 文件符号链接需要开发者模式/权限;不可用则跳过该断言。
            if std::os::windows::fs::symlink_file(&target, &link).is_err() {
                return;
            }
        }

        save_pi_prompt_file_in(tmp.path(), "AGENTS.md", "new").expect("save through link");

        assert_eq!(fs::read_to_string(&target).expect("target"), "new");
        let metadata = fs::symlink_metadata(&link).expect("link metadata");
        assert!(metadata.file_type().is_symlink());
    }

    #[test]
    fn each_name_maps_to_its_own_file() {
        let tmp = tempfile::tempdir().unwrap();

        save_pi_prompt_file_in(tmp.path(), "AGENTS.md", "a").expect("save a");
        save_pi_prompt_file_in(tmp.path(), "APPEND_SYSTEM.md", "c").expect("save c");

        assert_eq!(
            fs::read_to_string(tmp.path().join("AGENTS.md")).unwrap(),
            "a"
        );
        assert_eq!(
            fs::read_to_string(tmp.path().join("APPEND_SYSTEM.md")).unwrap(),
            "c"
        );
        // 不产生多余文件
        let names: Vec<String> = fs::read_dir(tmp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(names.len(), 2, "unexpected extra files: {names:?}");
    }
}
