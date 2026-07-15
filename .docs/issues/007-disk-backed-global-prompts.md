Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 76–90)

## What to build

Replace active prompt-profile management with one disk-backed editor for each of the six already-supported global prompt files. Make disk the only source of truth, stream external changes into an open editor, preserve manual-save ergonomics, protect dirty drafts on ordinary exit, and keep symbolic links intact.

## Acceptance criteria

- [ ] Claude Code, Codex, Gemini CLI, OpenCode, OpenClaw, and Hermes each expose one editor for their existing global prompt file.
- [ ] Claude Desktop does not gain a prompt editor.
- [ ] The prompt list, add/delete/enable/import profile workflow, and prompt-profile database reads are absent from active UI and backend behavior.
- [ ] Legacy prompt rows are left untouched but ignored, and official-to-Lite migration does not import them.
- [ ] Opening an existing file displays its exact UTF-8 text; an absent regular file displays empty.
- [ ] Explicit save creates a missing regular file and preserves leading/trailing whitespace.
- [ ] External edit or deletion refreshes the open editor in real time, and the disk version replaces any unsaved draft.
- [ ] Leaving the view or closing the app/window with an ordinary dirty draft requires confirmation.
- [ ] Reads, watches, and saves follow a symbolic-link target without replacing the link, including after link retargeting.
- [ ] A broken or inaccessible link refuses save with a path-only error.
- [ ] `resource=prompt` deep links return a clear unsupported result while all other deep-link resources retain existing behavior.
- [ ] Real-filesystem integration tests cover edit, delete, disk-wins, missing-file creation, whitespace, link preservation, retargeting, and broken-link failure.
- [ ] Full-App tests cover editor state, save, disk event handling, and exit confirmation.

## Blocked by

None - can start immediately
