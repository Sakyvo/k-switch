Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Replace name-based credential rejection with path-aware validation returning two distinct classes: blocking errors for invalid syntax and for common configuration that invades a declared provider routing path, and overridable warnings for everything that merely looks secret. A warning names the field path and never echoes the value.

## Acceptance criteria

- [x] Invalid TOML or JSON is rejected.
- [x] Common configuration writing a declared provider routing path is rejected.
- [x] Secret-looking names inside MCP-owned environment blocks produce an overridable warning rather than a rejection.
- [x] Numeric token-budget style fields no longer block a save.
- [x] Third-party MCP tokens and keys inside an MCP-owned environment block produce the same overridable warning.
- [x] Secret-looking names in unknown namespaces produce an overridable warning.
- [x] A warning names the field path only and never echoes the value.
- [x] The user can save anyway after a warning.
- [x] `default` discovery succeeds despite such warnings and flags the risk in the management view rather than refusing to read.
- [x] Automatic extraction follows the same grading and no longer silently drops legitimate MCP environment variables.
- [x] Backend tests cover both blocking classes, each warning class, extraction, and value-free warning payloads.
- [x] Frontend tests cover the save-anyway flow and the value-free warning text.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `021-codex-layered-provider-configuration.md`
