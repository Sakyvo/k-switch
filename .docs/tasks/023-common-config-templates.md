Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Turn user-created common-config profiles into reusable templates. A template is Lite-owned, excluded from scanning, and reaches disk only when explicitly applied — by an apply action, a current-provider save, or an actual switch. Once applied, the live `default` reflects that content, because disk holds exactly one current state.

## Acceptance criteria

- [x] User-created profiles are Lite-owned and excluded from disk scanning.
- [x] A copy-to-new-profile action captures the current `default` content.
- [x] A copied profile is frozen at the moment of copying and does not follow later disk changes.
- [x] Saving a template does not touch the Harness.
- [x] Merely opening, selecting, or editing a template draft does not write disk.
- [x] Saving or switching a provider that selects a template counts as explicitly applying it.
- [x] The read-only merged result is shown before anything is applied.
- [x] After a template is applied, the live `default` reflects that content.
- [x] A failed apply rolls back routing, the common portion, the proxy restore backup, and the provider selection together.
- [x] Editing a template selected by several providers does not rewrite any of them until each is next explicitly applied.
- [x] No hidden previous copy of `default` is retained.
- [x] Backend tests cover template save without disk write, apply, `default` following the applied content, and rollback.
- [x] Frontend tests cover the copy action, the apply preview, and the multi-provider non-propagation.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `021-codex-layered-provider-configuration.md`
