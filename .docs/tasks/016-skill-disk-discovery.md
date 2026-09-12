Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Replace the database-backed Skills list with disk discovery. Enumerate Skill locations for Claude, Codex, Gemini, OpenCode, Hermes, and the shared Skill location, returning each discovered item with its application, real path, kind (plain directory or symbolic link), link target where applicable, and a content hash. Group items into variants by content hash in the backend so every surface agrees on identity. Read disk when the page opens, watch the relevant locations while the page is visible, and stop watching on leave. The database keeps only auxiliary metadata such as installation source and notes.

## Acceptance criteria

- [x] The Skills page lists items found on disk and no longer sources content from the database.
- [x] Discovery covers Claude, Codex, Gemini, OpenCode, Hermes, and the shared Skill location.
- [x] Custom configuration directory overrides participate in discovery.
- [x] A missing directory yields an empty result and is not created by scanning.
- [x] Identical content across applications aggregates into one variant naming every application and every actual path.
- [x] Identical content in differently named directories still aggregates, with the directory difference marked.
- [x] Same-name items with differing content are returned as separate variants and are never merged.
- [x] Opening the page performs a full disk read; no list is served from a database copy.
- [x] External create, edit, and delete are reflected while the page is visible.
- [x] Watching stops when the page is left, with no background scanning of application directories.
- [x] OpenClaw is not scanned for Skills.
- [x] Backend tests cover discovery per application, aggregation, variant separation, directory-difference marking, custom overrides, and absent directories.
- [x] Frontend tests cover aggregated row rendering, application lists, and path display.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

None - can start immediately
