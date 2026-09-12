Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 16–20 and 29–32)

## What to build

Deliver the smallest complete official-to-Lite migration path: an empty Lite instance discovers one current official SQLite source, presents migrate versus fresh start, imports a representative provider set and current selections into Lite private data, commits atomically, and never writes Harness actual configuration. This establishes startup ordering and user-visible migration state before compatibility breadth is added.

## Acceptance criteria

- [x] Empty-instance detection ignores built-in presets and automatically generated defaults but rejects migration once user-created migratable configuration or an explicit onboarding choice exists.
- [x] When one supported official source with user data exists, first run presents clear “migrate” and “fresh start” actions instead of a promotional welcome.
- [x] When no official source exists, Lite enters the main application without a migration prompt.
- [x] Fresh start persists the decision and does not prompt again.
- [x] The tracer imports providers, unified providers represented by the source, their safe metadata/order, and current selections from one current official schema into the Lite database.
- [x] Migration runs before live import, default seeding, WebDAV startup, common-config initialization, prompt initialization, or proxy recovery can alter destination state.
- [x] Successful migration writes only Lite private state and leaves all Harness actual files byte-for-byte unchanged.
- [x] A safe mismatch between imported current selection and disk is reported without configuration values and without automatic correction.
- [x] Any tracer failure rolls back the destination to an empty retryable state and does not record fresh start.
- [x] Reopening after success does not repeat migration or duplicate records.
- [x] Rust integration tests cover success, fresh start, no source, rollback, retry, startup ordering, idempotence, and no-Harness-write.
- [x] Full-App integration tests cover the complete decision dialog and success/failure/retry states.

## Blocked by

- `001-independent-lite-identity.md`
- `002-utilitarian-lite-surface.md`
