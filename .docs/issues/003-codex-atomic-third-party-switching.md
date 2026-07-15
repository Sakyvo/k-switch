Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 50–51)

## What to build

Establish the non-negotiable Codex switching contract before newer features are added. A selected third-party provider must atomically project its credential into `auth.json` together with its `config.toml`, and any partial failure must restore the prior pair. Guard against accidentally importing the 3.16.5 preserve-official-login projection.

## Acceptance criteria

- [ ] Switching to a third-party Codex provider writes the selected `OPENAI_API_KEY` into live `auth.json`.
- [ ] The matching live `config.toml` is written in the same logical operation.
- [ ] Failure of either file write restores both previous live files and leaves the previous current-provider state intact.
- [ ] A successful switch updates current-provider state only after the live pair is valid.
- [ ] The selected third-party key is not moved exclusively into `experimental_bearer_token` in an attempt to preserve official login.
- [ ] Existing MCP/config content that the 3.15.0 switch contract intentionally preserves remains intact.
- [ ] Tests use isolated temporary Harness files and sentinel credentials, never the user's real Codex home.
- [ ] Regression coverage exercises success, first-write failure, second-write failure, and rollback failure reporting without exposing credential values.

## Blocked by

None - can start immediately
