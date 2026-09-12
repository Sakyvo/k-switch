Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Apply the same three-layer split to Claude and Gemini, declaring each application's own routing paths and keeping each application's profile collection independent.

## Acceptance criteria

- [x] The Claude provider editor presents routing, common, and read-only merged sections.
- [x] The Gemini provider editor presents the same three sections.
- [x] Claude routing holds its endpoint, authentication fields, and API format information only.
- [x] Gemini routing holds its endpoint, authentication fields, and protocol information only.
- [x] Each application keeps an independent profile collection; an identical profile name across applications does not mean a shared profile.
- [x] `default` behaves as a live disk view for each application.
- [x] The merged view uses the same read-only presentation and source colouring as Codex.
- [x] Backend tests cover each application's routing split, live `default` read, and composition.
- [x] Frontend tests cover both editors.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `021-codex-layered-provider-configuration.md`
