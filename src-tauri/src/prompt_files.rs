use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::JoinHandle;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::app_config::AppType;
use crate::codex_config::get_codex_auth_path;
use crate::config::get_claude_settings_path;
use crate::error::AppError;
use crate::gemini_config::get_gemini_dir;
use crate::openclaw_config::get_openclaw_dir;
use crate::opencode_config::get_opencode_dir;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalPromptFileSnapshot {
    pub path: PathBuf,
    pub content: String,
    pub exists: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum GlobalPromptFileObservation {
    Readable { exists: bool, content: String },
    Unreadable(String),
}

fn observe_global_prompt_file(path: &Path) -> GlobalPromptFileObservation {
    match read_global_prompt_file(path) {
        Ok(snapshot) => GlobalPromptFileObservation::Readable {
            exists: snapshot.exists,
            content: snapshot.content,
        },
        Err(error) => GlobalPromptFileObservation::Unreadable(error.to_string()),
    }
}

pub struct GlobalPromptFileWatcher {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl GlobalPromptFileWatcher {
    pub fn watch<F>(path: PathBuf, on_change: F) -> Result<Self, AppError>
    where
        F: Fn(PathBuf) + Send + 'static,
    {
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = stop.clone();
        let mut previous = observe_global_prompt_file(&path);
        let thread = std::thread::Builder::new()
            .name("global-prompt-watch".to_string())
            .spawn(move || {
                while !thread_stop.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(100));
                    let current = observe_global_prompt_file(&path);
                    if current != previous {
                        previous = current;
                        on_change(path.clone());
                    }
                }
            })
            .map_err(|error| AppError::Message(error.to_string()))?;

        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for GlobalPromptFileWatcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub fn read_global_prompt_file(path: &Path) -> Result<GlobalPromptFileSnapshot, AppError> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(GlobalPromptFileSnapshot {
                path: path.to_path_buf(),
                content: String::new(),
                exists: false,
            });
        }
        Err(error) => return Err(AppError::io(path, error)),
    }

    let content = std::fs::read_to_string(path).map_err(|error| AppError::io(path, error))?;
    Ok(GlobalPromptFileSnapshot {
        path: path.to_path_buf(),
        content: normalize_line_endings(&content),
        exists: true,
    })
}

/// 101：快照统一 LF 归一（\r\n / \r → \n）。磁盘字节不动，仅下发前端的形态归一，
/// 消除行尾差导致的脏位误判（ADR-0004 磁盘真相不变）。
fn normalize_line_endings(content: &str) -> String {
    if content.contains('\r') {
        content.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        content.to_string()
    }
}

/// 检测既有文件的主导行尾：CRLF 与 LF 计数比较；孤立 CR 也算 \r 形态。
/// 不存在或无法读取时返回 None（默认 LF）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DominantLineEnding {
    Crlf,
    Cr,
}

fn detect_dominant_line_ending(raw: &[u8]) -> Option<DominantLineEnding> {
    let mut crlf = 0usize;
    let mut lf = 0usize;
    let mut cr = 0usize;
    let mut prev_cr = false;
    for &b in raw {
        match b {
            b'\n' => {
                if prev_cr {
                    crlf += 1;
                } else {
                    lf += 1;
                }
            }
            b'\r' if !prev_cr => {
                cr += 1;
            }
            _ => {}
        }
        prev_cr = b == b'\r';
    }
    if crlf == 0 && lf == 0 && cr == 0 {
        return None;
    }
    if crlf > lf && crlf >= cr {
        Some(DominantLineEnding::Crlf)
    } else if cr > lf && cr > crlf {
        Some(DominantLineEnding::Cr)
    } else {
        None
    }
}

pub fn save_global_prompt_file(
    path: &Path,
    content: &str,
) -> Result<GlobalPromptFileSnapshot, AppError> {
    let write_path = match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            read_global_prompt_file(path)?;
            std::fs::canonicalize(path).map_err(|error| AppError::io(path, error))?
        }
        Ok(_) => path.to_path_buf(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => path.to_path_buf(),
        Err(error) => return Err(AppError::io(path, error)),
    };

    // 101：按目标既有文件的主导行尾落盘（无文件默认 LF），磁盘字节保留原行尾形态
    let dominant = std::fs::read(write_path.as_path())
        .ok()
        .and_then(|raw| detect_dominant_line_ending(&raw));
    let disk_content = match dominant {
        Some(DominantLineEnding::Crlf) => content.replace('\n', "\r\n"),
        Some(DominantLineEnding::Cr) => content.replace('\n', "\r"),
        _ => content.to_string(),
    };

    crate::config::write_text_file(&write_path, &disk_content)?;
    read_global_prompt_file(path)
}

/// 返回指定应用所使用的提示词文件路径。
pub fn prompt_file_path(app: &AppType) -> Result<PathBuf, AppError> {
    if matches!(app, AppType::ClaudeDesktop) {
        return Err(AppError::localized(
            "claude_desktop.prompts_unsupported",
            "Claude Desktop 暂不支持 Prompts",
            "Claude Desktop does not support Prompts",
        ));
    }

    let base_dir: PathBuf = match app {
        AppType::Claude => get_base_dir_with_fallback(get_claude_settings_path(), ".claude")?,
        AppType::Codex => get_base_dir_with_fallback(get_codex_auth_path(), ".codex")?,
        AppType::Gemini => get_gemini_dir(),
        AppType::OpenCode => get_opencode_dir(),
        AppType::OpenClaw => get_openclaw_dir(),
        AppType::Hermes => crate::hermes_config::get_hermes_dir(),
        AppType::ClaudeDesktop => unreachable!("handled above"),
    };

    let filename = match app {
        AppType::Claude => "CLAUDE.md",
        AppType::Codex => "AGENTS.md",
        AppType::Gemini => "GEMINI.md",
        AppType::OpenCode | AppType::OpenClaw | AppType::Hermes => "AGENTS.md",
        AppType::ClaudeDesktop => unreachable!("handled above"),
    };

    Ok(base_dir.join(filename))
}

fn get_base_dir_with_fallback(
    primary_path: PathBuf,
    fallback_dir: &str,
) -> Result<PathBuf, AppError> {
    primary_path
        .parent()
        .map(|p| p.to_path_buf())
        .or_else(|| dirs::home_dir().map(|h| h.join(fallback_dir)))
        .ok_or_else(|| {
            AppError::localized(
                "home_dir_not_found",
                format!("无法确定 {fallback_dir} 配置目录：用户主目录不存在"),
                format!("Cannot determine {fallback_dir} config directory: user home not found"),
            )
        })
}

#[cfg(test)]
mod eol_tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("k-switch-prompt-eol-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok();
        dir.join(name)
    }

    #[test]
    fn read_normalizes_crlf_and_cr_to_lf() {
        let path = temp_file("crlf.md");
        std::fs::write(&path, "a\r\nb\r\nc").unwrap();
        let snap = read_global_prompt_file(&path).unwrap();
        assert_eq!(snap.content, "a\nb\nc");

        std::fs::write(&path, "x\ry").unwrap();
        let snap = read_global_prompt_file(&path).unwrap();
        assert_eq!(snap.content, "x\ny");
    }

    #[test]
    fn save_preserves_dominant_crlf_on_disk_and_returns_lf_snapshot() {
        let path = temp_file("keep-crlf.md");
        std::fs::write(&path, "old\r\nline\r\n").unwrap();
        let snap = save_global_prompt_file(&path, "new\ncontent\n").unwrap();
        assert_eq!(snap.content, "new\ncontent\n");
        let raw = std::fs::read(&path).unwrap();
        assert_eq!(raw, b"new\r\ncontent\r\n");
    }

    #[test]
    fn save_to_lf_file_keeps_lf() {
        let path = temp_file("keep-lf.md");
        std::fs::write(&path, "old\nline\n").unwrap();
        save_global_prompt_file(&path, "new\ncontent\n").unwrap();
        let raw = std::fs::read(&path).unwrap();
        assert_eq!(raw, b"new\ncontent\n");
    }

    #[test]
    fn save_to_missing_file_uses_lf() {
        let path = temp_file(&format!(
            "missing-{}.md",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_file(&path);
        save_global_prompt_file(&path, "fresh\ncontent\n").unwrap();
        let raw = std::fs::read(&path).unwrap();
        assert_eq!(raw, b"fresh\ncontent\n");
    }

    #[test]
    fn save_to_lone_cr_file_preserves_cr() {
        let path = temp_file("keep-cr.md");
        std::fs::write(&path, "old\rline\r").unwrap();
        save_global_prompt_file(&path, "new\ncontent\n").unwrap();
        let raw = std::fs::read(&path).unwrap();
        assert_eq!(raw, b"new\rcontent\r");
    }
}
