Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Make every provider form project the latest disk or template content and recompute its merged preview on every change, while keeping the Harness write confined to the current provider's save or an actual switch. The merged result is computed by the backend from current disk state so no front-end mirror of disk content exists.

## Acceptance criteria

- [x] Opening a non-active provider shows the latest disk content in its common section immediately.
- [x] An external disk change updates a non-active provider's common section and merged preview with no stale cache.
- [x] The merged preview recomputes on every change without an extra button.
- [x] The merged result is computed by the backend from the latest disk content, never from a front-end mirror.
- [x] Saving a non-active provider stores only its routing and profile selection and does not write the Harness.
- [x] An actual switch re-reads disk and writes transactionally.
- [x] A save or switch never completes from a cached snapshot.
- [x] Composition calls from the editor are debounced.
- [x] Backend tests cover composition from current disk state and the transactional switch write.
- [x] Frontend tests cover projection of the latest content, recomputation on change, and the non-active save boundary.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `021-codex-layered-provider-configuration.md`
