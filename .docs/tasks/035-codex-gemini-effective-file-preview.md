Status: done

## Parent

.docs/prd/2026-08-17-provider-editor-and-entry-polish.md

## What to build

Extend the effective-file preview contract from issue 034 to Codex and Gemini as multi-file views with fixed, application-specific tab order. Codex shows `config.toml` then `auth.json`; Gemini shows `.env` then `settings.json`. Each tab renders the complete canonical file text from the same serializer as the write path, with masking, provenance colouring, line numbers, and read-only interaction identical to the Claude preview. Tabs always open on the main configuration file; the last-used tab is not remembered. Codex's atomic `auth.json` plus `config.toml` write behavior remains protected by its existing rollback tests.

## Acceptance criteria

- [x] Codex preview offers `config.toml` and `auth.json` as separate fixed tabs, in that order, opening on `config.toml`.
- [x] Gemini preview offers `.env` and `settings.json` as separate fixed tabs, in that order, opening on `.env`.
- [x] Tab order is stable across openings; the previously selected tab is not remembered.
- [x] Every tab shows complete canonical text identical to what the write transaction produces.
- [x] Masking, provenance colouring, missing-file status, line numbers, and read-only selection/copy behave exactly as in the Claude preview.
- [x] Credentials in `auth.json` and `.env` are masked before leaving the backend while keys and structure remain visible.
- [x] Existing Codex atomic-write and rollback tests continue to pass unchanged in behavior.
- [x] Backend tests cover multi-file ordering, per-file status, and redaction for Codex and Gemini.
- [x] Frontend tests cover fixed tabs, default tab, and parity with the Claude preview interactions.
- [x] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

- 034-claude-effective-file-preview.md
