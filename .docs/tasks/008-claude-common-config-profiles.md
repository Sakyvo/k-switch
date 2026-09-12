Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 91 and 95–121, Claude scope)

## What to build

Deliver the first complete named common-config profile path for Claude. Persist stable profiles and provider references, manage them inside the provider workflow, derive effective configuration from provider base plus profile, materialize on detach, and coordinate current Harness writes with database changes as a profile save transaction.

## Acceptance criteria

- [x] Claude has an independent profile collection with stable IDs and a `default` profile containing `includeCoAuthoredBy: false`.
- [x] The `default` profile cannot be renamed or deleted.
- [x] New names use `new-config`, then numeric suffixes on case-insensitive collision; all names are case-insensitively unique within Claude.
- [x] A Claude provider references one stable profile ID or explicitly uses none, and profile rename preserves references.
- [x] Deletion is refused while a provider or new-provider policy references the profile.
- [x] Provider base configuration remains separate from the reference; effective configuration recursively merges objects and replaces profile scalars/arrays.
- [x] Removing a profile field reveals the provider base value, and `null` remains a literal value rather than a delete instruction.
- [x] Claude credentials, endpoints, provider definitions, and private-key material are rejected by field path without echoing values.
- [x] Manually authored Claude general/Fable/Opus/Sonnet/Haiku model fields may override base; automatic extraction strips model fields.
- [x] Detaching materializes the current effective configuration into provider base before clearing the reference.
- [x] Switching A directly to B recomputes base plus B; detach-then-select preserves A only through explicit materialization.
- [x] Profile editor save and outer provider form save have independent dirty states and exit warnings.
- [x] Saving a profile used by the current Claude provider updates database and live Harness all-or-nothing; injected failure restores both and leaves the draft dirty.
- [x] Inactive providers are not written immediately and derive the new effective configuration on their next switch.
- [x] Rust integration and React workflow tests cover lifecycle, merge, validation, detach, rename/delete guards, current write, inactive deferral, and rollback.

## Blocked by

None - can start immediately

## Verification

- Database and provider-service tests cover schema v10-to-v11 migration, the Claude `default` seed, stable IDs, deterministic and case-insensitive names, immutable default behavior, provider/policy deletion guards, and profile-reference preservation across rename.
- Claude effective-config tests cover recursive object merge, scalar/array replacement, literal `null`, base-value reveal after profile-field removal, detach materialization, direct A-to-B recomposition, and inactive-provider deferral.
- Validation and extraction tests cover path-only rejection of credentials, endpoints, provider definitions, named and content-detected private keys, numeric `*_TOKENS`, explicit general/Fable/Opus/Sonnet/Haiku overrides, and stripping all five model fields plus four supported display-name fields during automatic extraction.
- Transaction tests cover current-provider database/live rollback, ordinary update and reference-change rollback, and proxy takeover rollback of both placeholder live configuration and the existing restore backup without exposing its credential values.
- React tests cover profile lifecycle, extraction, independent profile/provider drafts, failed-save dirty retention, close/switch/create exit warnings, default deletion protection, provider-reference submission, local provider-metadata dirty tracking, and Add/Edit cancel/back/Escape guards. A real `providersApi`/`configApi` integration test crosses the Tauri invoke mock and MSW boundary.
- Full verification passes: TypeScript, project Prettier, Vite production build, 56 frontend files with 298 tests, Rust formatting, Clippy with warnings denied, 1199 Rust unit tests plus all integration tests, the complete `test-hooks` suite, and `git diff --check`.
- Release smoke should create, rename, apply, detach, and delete Claude profiles; edit the current profile both with and without Lite proxy takeover; inject a real Harness write failure; and verify no API key or restore-backup content appears in UI errors or logs.
