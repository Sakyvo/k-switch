# ADR 0008: Pi Provider Data Is Disk-Truth Against models.json, Never in the Database

## Status

Accepted (2026-09-07)

## Context

Unlike Claude Code or Codex — where each switch writes one provider's configuration — pi keeps *all* custom providers in a single mother file, `~/.pi/agent/models.json`, with provider order encoded as object key order, and reloads it live. A third-party tool (Pi Switch) demonstrates the failure mode we refuse to repeat: it keeps provider data in its own store, writes the disk file by overwrite instead of merge, never re-reads the disk, and even mutates pi's own settings — silently destroying user configuration. Meanwhile every other app in K Switch manages providers through the provider database, so the "obvious" implementation path is to import models.json into the database once and treat the database as truth.

That obvious path recreates exactly the divergence being rejected: any external edit to models.json (by pi itself, by hand, by another tool) is invisible until the next save overwrites it.

## Decision

Pi provider and model data is managed **disk-truth**: `models.json` is the sole source of truth (the *Pi 供应商母配置* term in CONTEXT.md). Concretely:

- All reads and writes go through one injectable document layer that preserves ordering (provider key order, model array order) and passes unknown fields through untouched; writes are atomic and happen only on explicit save.
- A file watcher (reusing the global-prompt-file mechanism) pushes disk state to the UI; external modification replaces unsaved editor content in real time — the same disk-replacement semantics as global prompt files (ADR 0004). Because the UI always tracks the disk, save needs no conflict merge or version rejection at all.
- No database table, schema migration, or AppType variant is created for pi; the pi page is a parallel frontend surface whose commands wrap the document layer.
- There is no enable toggle (key presence *is* enablement) and no current-provider concept. K Switch never reads pi's `auth.json` and never writes `settings.json` (`defaultProvider`/`defaultModel` are pi's own; a rename that hits the default provider only warns, detected read-only).
- Availability testing reuses the existing stream-check core with an explicit in-form target (the provider's unsaved form state plus the selected model); pi has no app-wide or homepage test target.

## Considered Options

- **Database import at first run** (parity with the other seven apps): rejected — reproduces Pi Switch's not-reading-disk failure; subsequent saves overwrite external edits.
- **Hybrid store** (disk holds enabled providers, the database holds disabled ones): rejected — restores a second source of truth and double-write edge cases for zero user need.
- **Save-time merge or version-check rejection** (upstream v3.20.0's choice): superseded — the watcher plus disk-replacement keeps the UI continuously equal to disk, so there is no stale in-memory state to merge or reject at save time.
- **Database-backed additive integration** (upstream v3.20.3's shape — pi providers live in its provider database with an enable toggle, `isInConfig` card highlighting, and models.json as a written-through projection): reviewed 2026-09-14 against upstream screenshots and reaffirmed as rejected — it reintroduces a second source of truth, the enable notion this ADR deletes, and a potential live-write path into pi's own configuration area. Only upstream's card/form interaction details are reference material for us; none of its pi data semantics carry over.

## Consequences

- Pi data cannot flow into WebDAV sync, deep-link import, proxy takeover, failover, or tray integration; all are out of scope rather than bugs (PRD 2026-09-07-pi-provider-management).
- External edits made while the page is open visibly discard unsaved UI edits — this is the accepted disk-replacement contract, matching global prompt files.
- Tests concentrate on the document layer (round-trip fidelity, ordering, file-state classification, provider/model operation semantics); nothing exercises a database for pi.
- The terminology lives in CONTEXT.md (*Pi 供应商母配置*, *Pi 模型初值*, *Pi 供应商内模型测试*) so future sessions reuse the same words.
