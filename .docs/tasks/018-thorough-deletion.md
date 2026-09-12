Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Make deletion follow disk truth. Deleting an aggregated variant removes every disk instance it represents across applications, regardless of whether Lite, an external tool, or the user created it, and clears the associated auxiliary metadata. Same-name variants with differing content are untouched. Establish the shared backup-and-rollback primitive that explicit distribution and first-run retargeting will reuse.

## Acceptance criteria

- [x] Deleting a variant removes every represented instance across all applications.
- [x] Items created outside Lite are deleted on the same terms as Lite-installed ones.
- [x] A same-name variant with different content is unaffected.
- [x] MCP deletion removes only the addressed server entry, leaving other servers and unrelated settings intact.
- [x] Deleting a Skill symbolic link removes the link only; the external target survives.
- [x] Deleting a Skill entity directory removes that directory.
- [x] Associated auxiliary metadata is cleared on deletion.
- [x] A backup is taken before deletion.
- [x] Deletion is atomic across applications and restores everything on any failure.
- [x] An explicit aggregated MCP deletion includes its Claude Desktop instance.
- [x] Deletion re-reads disk first and aborts with a refresh when the disk changed.
- [x] Backend tests cover multi-application deletion, variant isolation, symbolic-link handling, partial-failure rollback, and the Claude Desktop case.
- [x] Frontend tests cover the deletion confirmation and its stated reach.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `016-skill-disk-discovery.md`
- `017-mcp-disk-discovery.md`
