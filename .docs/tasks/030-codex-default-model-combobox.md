Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Replace the native Codex global default model control with an editable rounded combo box built from the project's own component system, preserving the ability to enter any model identifier. Reorder the provider editor so the configuration file appears above the credential file.

## Acceptance criteria

- [x] The Codex global default model control is an editable combo box matching the project's component styling.
- [x] Any model identifier can be typed, not only candidates from the list.
- [x] Selecting a candidate saves immediately.
- [x] A typed value saves on blur or on Enter.
- [x] Escape restores the last saved value.
- [x] The control is not reduced to a fixed-choice select.
- [x] The provider editor shows the configuration file above the credential file.
- [x] Frontend tests cover candidate selection, custom input, blur, Enter, Escape, and the section order.
- [x] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

None - can start immediately
