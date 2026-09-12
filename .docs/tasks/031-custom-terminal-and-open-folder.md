Status: done

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Allow a custom terminal executable with an explicitly chosen launch protocol, so portable and non-standard installations work without Lite guessing arguments. Add an open-folder action to every configuration directory row that opens the path currently displayed there.

## Acceptance criteria

- [x] A custom terminal executable can be selected on Windows.
- [x] A launch protocol is chosen alongside it from command prompt, PowerShell, and Windows Terminal.
- [x] A protocol is recommended from the file name and remains manually changeable.
- [x] The executable is validated on save for existence and extension.
- [x] A path that stops working falls back to the system default terminal with a notice, and the saved setting is not cleared.
- [x] Every configuration directory row, for Lite and for each Harness, has an open-folder action.
- [x] The action opens the path currently displayed in that row.
- [x] A missing directory is created and then opened.
- [x] Opening an unsaved draft path does not persist that path.
- [x] A failure to open is reported without changing the path.
- [x] Backend tests cover executable validation, protocol handling, fallback on an invalid path, and directory creation.
- [x] Frontend tests cover the custom terminal control states and the open-folder action across rows.
- [x] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

None - can start immediately
