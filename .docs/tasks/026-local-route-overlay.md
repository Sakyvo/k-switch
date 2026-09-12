Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Formalize the local-route transient overlay as a post-composition substitution applied immediately before the Harness write. It is not a persisted configuration layer, has no profile representation, and is never absorbed by disk discovery.

## Acceptance criteria

- [x] The overlay is applied after composition, immediately before the Harness write, and is not a persisted layer.
- [x] The merged view marks overlaid fields distinctly from routing and common content.
- [x] Lite's proxy address, placeholder token, and ownership marker are never absorbed into `default` or into provider routing configuration.
- [x] Non-routing fields changed by external tools during takeover are still discovered into `default`.
- [x] After losing takeover ownership, Lite cleans only its own state and sensitive backups and does not overwrite the Harness.
- [x] A save or switch during takeover updates the restore backup while keeping the overlay on disk.
- [x] Any failure during a takeover save or switch rolls the whole operation back.
- [x] Backend tests cover overlay application, non-absorption during discovery, ownership loss, and the takeover save path.
- [x] Frontend tests cover the overlay marking in the merged view.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `021-codex-layered-provider-configuration.md`
