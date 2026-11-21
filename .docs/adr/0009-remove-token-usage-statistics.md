# ADR 0009: Remove Token Usage Statistics Entirely

## Status

Accepted (2026-09-13)

## Context

K Switch inherits the upstream token-usage statistics subsystem: a settings tab backed by
`UsageDashboard` (trend charts, per-model/per-provider tables, pricing), a top-toolbar
entry button, a proxy-side collection pipeline (`usage_stats.rs`, `session_usage*.rs`,
usage extraction in `response_processor.rs`), and four persisted tables
(`proxy_request_logs`, `model_pricing`, `usage_daily_rollups`, `session_log_sync`).

The fork's product stance (ADR 0001, CONTEXT.md "小工具形态") values a lean tool surface.
The statistics feature is the heaviest optional feature inherited: it holds tens of
thousands of rows of request history per instance, consumes proxy hot-path processing,
and duplicates what provider-side consoles already show. US decision: remove the feature
altogether, including the already-persisted local data.

## Decision

1. **Remove the UI**: the "使用统计" settings tab, its `UsageDashboard` component tree
   (pricing editor, request-log tables, trend charts), the top-toolbar statistics entry
   button, and every settings `defaultTab = "usage"` jump.
2. **Stop collecting**: remove the usage-statistics command modules and the proxy
   request-logging / session-import / response usage-extraction pipelines associated with
   the feature only.
3. **Drop the four tables** via the next schema migration (v14): `proxy_request_logs`,
   `model_pricing`, `usage_daily_rollups`, `session_log_sync`. Historical data is deleted
   on upgrade; no export path is offered (values were reconstructible from sessions if
   ever needed).
4. **Keep sibling features that merely share vocabulary**: the BYOK quota query scripts
   (`UsageScriptModal`, provider-card quota footers) and the model-test-target panel are
   NOT token statistics and remain. The sessions browser keeps reading session files from
   disk (ADR 0005); any lingering dependency on `session_log_sync` must be re-routed to
   direct disk reads, which is verified during implementation, and the backup/restore and
   official-migration code paths that referenced the dropped tables are trimmed to match.

## Consequences

- Downgrading across v14 loses nothing else, but the deleted tables cannot be restored
  without restoring a pre-upgrade database backup.
- Upstream backports touching usage statistics will conflict by design; the selective
  backport policy (ADR 0002) explicitly excludes this subsystem from being re-imported.
- `~/.k-switch/` stops growing from statistics; proxy hot path drops one write per
  request.

## Rejected alternatives

- **Hide the UI but keep collecting and storing** — cheaper to do, but contradicts the
  decision's intent: the feature's cost is precisely the ongoing collection and storage.
- **Keep data collection, drop only the UI** — same failure as above.
- **Export history before dropping** — no consumer in the fork would ever read such an
  export; offering it would create a new artifact surface for a feature being retired.
