Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Copy or link a discovered variant to chosen applications as a one-shot explicit action that creates no ongoing synchronization relationship. Handle same-name conflicts per target with an explicit user decision, back up before overwriting, write atomically, and roll the whole batch back on any failure.

## Acceptance criteria

- [x] Distribution is user-initiated and creates no ongoing synchronization relationship.
- [x] A target already holding identical content is skipped without writing.
- [x] A same-name conflict is presented per target with source, destination, and a difference summary.
- [x] The user chooses keep-destination or overwrite-with-source; no field-level merging occurs.
- [x] A Skill target directory name can be set before distributing.
- [x] A chosen target directory name is validated for path safety and directory conflicts.
- [x] A backup is taken before any overwrite.
- [x] A failure on one target rolls the whole batch back, leaving no half-written targets.
- [x] Replacing a Skill symbolic link replaces the link only, never its external target.
- [x] MCP distribution changes only the selected server entry.
- [x] Claude Desktop is excluded from ordinary distribution.
- [x] An explicit copy mode chosen by the user produces independent instances as requested.
- [x] Distribution re-reads disk first and aborts when the disk changed.
- [x] Backend tests cover skip, both conflict resolutions, directory renaming and validation, symbolic-link replacement, and batch rollback.
- [x] Frontend tests cover the per-target confirmation flow and mode selection.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `016-skill-disk-discovery.md`
- `017-mcp-disk-discovery.md`
