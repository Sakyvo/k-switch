Status: done

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Stop carrying integration items that have no disk instance. An MCP server enabled in no application, and a Skill in an official master referenced by no application, have nowhere to live under disk truth: skip them and report the count and names without values. Reduce the MCP table import to auxiliary metadata, and stop copying official master Skill files into a Lite-private directory.

## Acceptance criteria

- [x] MCP servers enabled in no application are not migrated.
- [x] The skipped MCP count and names are reported without commands, environment variables, or any other value.
- [x] Skills in an official master referenced by no application are not taken over, and their count is reported.
- [x] The MCP table import is reduced to auxiliary metadata and never supplies configuration content.
- [x] Official master Skill files are no longer copied into a Lite-private directory.
- [x] A skipped item becomes visible in Lite once it is enabled in any application and discovered.
- [x] Backend tests cover the skip, the value-free report, the metadata-only import, and later discovery after external enablement.
- [x] Frontend tests cover the migration report presentation.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `017-mcp-disk-discovery.md`
- `027-layered-configuration-migration.md`
