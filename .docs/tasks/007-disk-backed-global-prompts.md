Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 76–90)

## What to build

Replace active prompt-profile management with one disk-backed editor for each of the six already-supported global prompt files. Make disk the only source of truth, stream external changes into an open editor, preserve manual-save ergonomics, protect dirty drafts on ordinary exit, and keep symbolic links intact.

## Acceptance criteria

- [x] Claude Code, Codex, Gemini CLI, OpenCode, OpenClaw, and Hermes each expose one editor for their existing global prompt file.
- [x] Claude Desktop does not gain a prompt editor.
- [x] The prompt list, add/delete/enable/import profile workflow, and prompt-profile database reads are absent from active UI and backend behavior.
- [x] Legacy prompt rows are left untouched but ignored, and official-to-Lite migration does not import them.
- [x] Opening an existing file displays its exact UTF-8 text; an absent regular file displays empty.
- [x] Explicit save creates a missing regular file and preserves leading/trailing whitespace.
- [x] External edit or deletion refreshes the open editor in real time, and the disk version replaces any unsaved draft.
- [x] Leaving the view or closing the app/window with an ordinary dirty draft requires confirmation.
- [x] Reads, watches, and saves follow a symbolic-link target without replacing the link, including after link retargeting.
- [x] A broken or inaccessible link refuses save with a path-only error.
- [x] `resource=prompt` deep links return a clear unsupported result while all other deep-link resources retain existing behavior.
- [x] Real-filesystem integration tests cover edit, delete, disk-wins, missing-file creation, whitespace, link preservation, retargeting, and broken-link failure.
- [x] Full-App tests cover editor state, save, disk event handling, and exit confirmation.

## Blocked by

None - can start immediately

## Verification

- `global_prompts` runs 10 real-filesystem tests for exact UTF-8 reads, absent-file behavior, whitespace-preserving creation, edit/delete watching, symbolic-link preservation and retargeting, and broken or unreadable target refusal without draft leakage.
- Rust command, database migration, and deep-link tests cover reason-only dirty-exit events, legacy prompt-row preservation without profile import, explicit Prompt deep-link rejection, and unchanged supported deep-link parsing.
- `PromptPanel` runs 10 component tests for one-editor state, exact save, disk-wins behavior, out-of-order refresh protection, save/event races, exit confirmation, and late listener/watcher cleanup under React Strict Mode.
- Full-App tests cover all six supported Harness paths, Claude Desktop exclusion, save, disk events, back/Escape/settings navigation guards, and app-exit confirmation.
- Static audits find no active legacy Prompt CRUD/import symbols or obsolete Prompt import UI copy; Chinese, English, and Japanese locale key sets match. The three user-manual pages document only the disk-backed workflow.
- Full verification passes: TypeScript, Prettier, Vite production build, 51 frontend files with 281 tests, Rust formatting, Clippy with warnings denied, 1198 Rust unit tests, and all Rust integration tests.
- Release smoke should exercise real external edits, deletion, link retargeting, title-bar close, OS quit, and tray quit on Windows and macOS; Linux should retain its existing platform behavior.
