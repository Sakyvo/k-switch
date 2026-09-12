Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Remove the model test configuration's inline save button and fold its edits into the settings page draft, so the page has a single save action. Leaving the page with an unsaved draft reuses the existing discard-changes prompt.

## Acceptance criteria

- [x] The inline save button is removed from the model test configuration panel.
- [x] Edits enter the settings page draft immediately.
- [x] Switching settings tabs or collapsing the section does not lose the draft and does not prompt.
- [x] The page-level save submits model test configuration together with other pending settings.
- [x] A failed model test save keeps the page open with a clear message and preserves the draft.
- [x] Leaving the settings page with an unsaved model test draft reuses the existing discard-changes prompt.
- [x] Discarding restores the stored model test configuration and leaves the page.
- [x] Choosing to continue editing stays on the page.
- [x] Changing a setting that already saves immediately does not trigger the prompt.
- [x] Frontend tests cover the draft, the page-level save, the discard prompt, and the immediate-setting exclusion.
- [x] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

None - can start immediately
