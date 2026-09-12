Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Apply the same disk discovery to MCP. Enumerate MCP servers from the configuration files of Claude, Codex, Gemini, OpenCode, and Hermes, plus Claude Desktop as a secondary compatibility target. Reuse the variant aggregation, watch lifecycle, and auxiliary-metadata rules established for Skills. An MCP discovered item carries the configuration file path that holds it rather than a directory.

## Acceptance criteria

- [x] The MCP page lists servers found in each application's configuration file rather than database records.
- [x] A server added by an external tool appears while the page is visible.
- [x] A server hand-written into a configuration file is discovered on the same terms.
- [x] Claude Desktop MCP servers are discovered as a secondary compatibility target.
- [x] Claude Desktop is excluded from ordinary editing.
- [x] OpenClaw is not scanned for MCP.
- [x] Same-name servers with differing content are separate variants.
- [x] An aggregated row shows the holding configuration file path for each application.
- [x] The watch lifecycle matches the Skills page: read on open, watch while visible, stop on leave.
- [x] Backend tests cover per-application parsing, aggregation, and variant separation.
- [x] Frontend tests cover the aggregated presentation and the Claude Desktop read-only state.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `016-skill-disk-discovery.md`
