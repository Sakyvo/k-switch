Status: done

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Migrate existing Lite data into the layered model. The live Harness stays the source of truth: its non-routing portion becomes the new `default`, and each legacy provider is split into minimal routing state plus its former common portion. Differing common content becomes a deduplicated migration profile. The migration touches only Lite-owned data.

## Acceptance criteria

- [x] The live Harness's non-routing content becomes the new `default`, and an obsolete database-backed `default` never overwrites it.
- [x] During proxy takeover the local-route overlay is stripped before deriving `default`.
- [x] Each legacy provider is split into routing configuration plus its former common portion.
- [x] A legacy common portion equal to `default` selects `default`.
- [x] A differing legacy common portion becomes a user-created migration profile that the provider selects.
- [x] Providers whose legacy common portions are exactly equal share one migration profile.
- [x] Existing user-created profiles are preserved unchanged.
- [x] Migration changes only Lite-owned data and never writes the Harness.
- [x] The migration is a single transaction that rolls back on failure and refuses to run from a half-migrated state.
- [x] Reports and errors contain provider identifiers, profile names, and field paths only, with no configuration values.
- [x] A non-active provider writes the Harness only when it is next actually switched in.
- [x] A new schema version accompanies the change, with a compatibility test for the previous schema.
- [x] An unknown future schema is still refused rather than read.
- [x] Backend tests cover the split, deduplication, preservation of existing profiles, rollback, and the value-free report.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `021-codex-layered-provider-configuration.md`
- `023-common-config-templates.md`
