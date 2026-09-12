Status: review

## Parent

.docs/prd/2026-08-17-provider-editor-and-entry-polish.md

## What to build

Stabilize provider form hydration so opening an existing provider never produces phantom edits. The form establishes its dirty baseline only after all asynchronous provider, preset, profile, and structured-config state has settled; state derived from persisted configuration, formatting, preset hydration, profile projection, or external disk refresh never counts as a user edit. Claude route extraction distinguishes "not yet hydrated" from "empty": an existing Base URL remains present after the form loads, and a hidden or temporarily unresolved control never removes, clears, normalizes, or reformats the persisted route value. External disk replacement installs a new snapshot, clears dirty state, and notifies the user per the existing disk-truth contract. Applies uniformly to Claude, Codex, and Gemini layered editors.

## Acceptance criteria

- [x] Opening an unchanged provider leaves the form clean; exiting never prompts to discard imaginary edits.
- [x] An existing Claude Base URL is still present after the form finishes loading.
- [x] Initialization, formatting, profile projection, and external refresh do not mark the form dirty.
- [x] Hiding the Base URL control or leaving a category temporarily unloaded does not delete, clear, or rewrite the persisted route value.
- [x] Clearing the route is a deliberate user action and shows up in the dirty comparison.
- [ ] An external Harness change replaces the open draft, resets the baseline, and surfaces a notice. (manual: disk-watch toast + layered preview refetch exist; full draft replacement needs live-app verification)
- [x] The same no-phantom-dirty invariant holds for Claude, Codex, and Gemini forms.
- [x] Frontend tests assert no dirty warning after projection-only updates and reset on external replacement.
- [x] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

None - can start immediately
