//! 会话扫描结果的进程内缓存。
//!
//! 契约见 `.docs/spec/session-scan-cache.md`：扫描一次要读全部 provider 的会话
//! 文件，pi 目录冷盘首访以十秒计，因此把结果缓存在进程内并允许后台刷新。

use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::SessionMeta;

/// 缓存有效期。过期后先返回旧值，再在后台重扫。
pub const DEFAULT_TTL: Duration = Duration::from_secs(60);

/// 调用方需要对缓存做什么。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// 缓存新鲜，直接使用。
    Cached,
    /// 缓存过期，先用旧值、再安排后台刷新。
    Stale,
    /// 没有可用缓存，必须同步扫描。
    Empty,
}

struct Inner {
    entries: Option<Vec<SessionMeta>>,
    completed_at: Option<Instant>,
    refreshing: bool,
}

pub struct SessionScanCache {
    inner: Mutex<Inner>,
    ttl: Duration,
}

impl Default for SessionScanCache {
    fn default() -> Self {
        Self::new(DEFAULT_TTL)
    }
}

impl SessionScanCache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            inner: Mutex::new(Inner {
                entries: None,
                completed_at: None,
                refreshing: false,
            }),
            ttl,
        }
    }

    /// 判定当前应该走哪条路径。`force` 一律强制重扫。
    pub fn decide(&self, force: bool, now: Instant) -> Decision {
        if force {
            return Decision::Empty;
        }

        let inner = self.lock();
        if inner.entries.is_none() {
            return Decision::Empty;
        }
        match inner.completed_at {
            Some(completed_at) if is_fresh(completed_at, now, self.ttl) => Decision::Cached,
            _ => Decision::Stale,
        }
    }

    /// 当前快照。永不阻塞调用方去等扫描。
    pub fn snapshot(&self) -> Option<Vec<SessionMeta>> {
        self.lock().entries.clone()
    }

    /// 写入一次完整扫描的结果。
    pub fn store(&self, entries: Vec<SessionMeta>, now: Instant) {
        let mut inner = self.lock();
        inner.entries = Some(entries);
        inner.completed_at = Some(now);
        inner.refreshing = false;
    }

    /// 尝试占住后台刷新资格；已有刷新在跑时返回 `false`。
    pub fn begin_background_refresh(&self) -> bool {
        let mut inner = self.lock();
        if inner.refreshing {
            return false;
        }
        inner.refreshing = true;
        true
    }

    /// 后台刷新收尾。无论成功失败都要释放刷新资格。
    pub fn finish_background_refresh(&self, entries: Option<Vec<SessionMeta>>, now: Instant) {
        let mut inner = self.lock();
        inner.refreshing = false;
        if let Some(entries) = entries {
            inner.entries = Some(entries);
            inner.completed_at = Some(now);
        }
    }

    /// 删除已经落盘后同步缓存：移除对应条目并标记过期。
    ///
    /// 只标记过期而不移除会让已删会话在后台刷新完成前重新出现在列表里。
    pub fn forget(&self, provider_id: &str, session_id: &str) {
        let mut inner = self.lock();
        let mut removed = false;
        if let Some(entries) = inner.entries.as_mut() {
            let before = entries.len();
            entries
                .retain(|meta| !(meta.provider_id == provider_id && meta.session_id == session_id));
            removed = entries.len() != before;
        }
        if removed {
            inner.completed_at = None;
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        // 缓存只是加速层：某次扫描线程 panic 不能把整个会话页锁死。
        self.inner.lock().unwrap_or_else(|err| err.into_inner())
    }
}

fn is_fresh(completed_at: Instant, now: Instant, ttl: Duration) -> bool {
    completed_at
        .checked_add(ttl)
        .map(|deadline| now < deadline)
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(provider_id: &str, session_id: &str) -> SessionMeta {
        SessionMeta {
            provider_id: provider_id.to_string(),
            session_id: session_id.to_string(),
            title: None,
            summary: None,
            project_dir: None,
            created_at: None,
            last_active_at: None,
            source_path: None,
            resume_command: None,
        }
    }

    fn cache_with(entries: Vec<SessionMeta>, completed_at: Instant) -> SessionScanCache {
        let cache = SessionScanCache::new(Duration::from_secs(60));
        cache.store(entries, completed_at);
        cache
    }

    #[test]
    fn empty_cache_requires_scan() {
        let cache = SessionScanCache::default();
        assert_eq!(cache.decide(false, Instant::now()), Decision::Empty);
    }

    #[test]
    fn fresh_cache_is_used_without_scanning() {
        let now = Instant::now();
        let cache = cache_with(vec![meta("pi", "a")], now);

        assert_eq!(
            cache.decide(false, now + Duration::from_secs(30)),
            Decision::Cached
        );
        assert_eq!(cache.snapshot().unwrap().len(), 1);
    }

    #[test]
    fn expired_cache_is_stale_but_still_readable() {
        let now = Instant::now();
        let cache = cache_with(vec![meta("pi", "a")], now);

        assert_eq!(
            cache.decide(false, now + Duration::from_secs(61)),
            Decision::Stale
        );
        assert_eq!(
            cache.snapshot().unwrap().len(),
            1,
            "stale cache must stay readable"
        );
    }

    #[test]
    fn force_ignores_fresh_cache() {
        let now = Instant::now();
        let cache = cache_with(vec![meta("pi", "a")], now);

        assert_eq!(cache.decide(true, now), Decision::Empty);
    }

    #[test]
    fn forgetting_a_session_removes_it_and_marks_stale() {
        let now = Instant::now();
        let cache = cache_with(vec![meta("pi", "a"), meta("pi", "b")], now);

        cache.forget("pi", "a");

        let left = cache.snapshot().expect("entries stay readable");
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].session_id, "b");
        assert_eq!(cache.decide(false, now), Decision::Stale);
    }

    #[test]
    fn forgetting_other_provider_leaves_entries_untouched() {
        let now = Instant::now();
        let cache = cache_with(vec![meta("pi", "a")], now);

        cache.forget("codex", "a");

        assert_eq!(cache.snapshot().unwrap().len(), 1);
        assert_eq!(cache.decide(false, now), Decision::Cached);
    }

    #[test]
    fn only_one_background_refresh_runs_at_a_time() {
        let cache = SessionScanCache::default();

        assert!(cache.begin_background_refresh());
        assert!(!cache.begin_background_refresh());

        cache.finish_background_refresh(None, Instant::now());
        assert!(cache.begin_background_refresh());
    }

    #[test]
    fn failed_background_refresh_keeps_old_entries() {
        let now = Instant::now();
        let cache = cache_with(vec![meta("pi", "a")], now);

        assert!(cache.begin_background_refresh());
        cache.finish_background_refresh(None, now);

        assert_eq!(cache.snapshot().unwrap().len(), 1);
        assert_eq!(cache.decide(false, now), Decision::Cached);
    }

    #[test]
    fn successful_background_refresh_replaces_entries() {
        let now = Instant::now();
        let cache = cache_with(vec![meta("pi", "a")], now);

        assert!(cache.begin_background_refresh());
        cache.finish_background_refresh(Some(vec![meta("pi", "a"), meta("pi", "b")]), now);

        assert_eq!(cache.snapshot().unwrap().len(), 2);
        assert!(
            cache.begin_background_refresh(),
            "refresh slot must be released"
        );
    }
}
