Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Split the Codex provider editor into provider routing configuration, common configuration, and a read-only merged view of the effective configuration, backed by a backend composition command that also returns a provenance map. Declare the Codex routing paths so the layer boundary is enforced rather than conventional. Make the undeletable `default` common-config profile a live view of the Harness's own disk configuration instead of a database copy.

This replaces the previously proposed greyed-out mixed editor and its detach-and-materialize confirmation, which are cancelled.

## Acceptance criteria

- [x] The Codex provider editor presents routing, common, and read-only merged sections from top to bottom.
- [x] Codex routing holds the endpoint, credential, protocol, and the provider definition Codex needs to run, and nothing else.
- [x] The credential is not duplicated into the main configuration when the credential file can supply it.
- [x] Models, MCP, hooks, projects, interface settings, and approval policy are treated as common configuration.
- [x] Codex menu mappings remain provider-owned.
- [x] An unrecognized field is treated as common configuration rather than discarded.
- [x] `default` is undeletable and is read live from disk each time it is opened.
- [x] Routing fields and the local-route transient overlay are stripped from the `default` view.
- [x] Saving `default` atomically rewrites only the non-routing portion, preserving the active provider route and any owned proxy overlay.
- [x] Lite stores no copy of `default`; every provider referencing it uses the latest disk content.
- [x] An external change while `default` is open replaces the Lite draft with a clear notice.
- [x] The composition command returns the routing portion, the common portion, the merged result, and a provenance map.
- [x] The merged view is read-only.
- [x] The merged view distinguishes routing, common, and local-route overlay content by background colour.
- [x] Common configuration cannot contain a declared routing path; any residual conflict resolves in favour of provider routing.
- [x] A `null` value is treated as an ordinary configuration value, not a delete instruction.
- [x] Selecting no common configuration yields routing only, with nothing from the profile materialized into the provider.
- [x] Backend tests cover the routing split, live `default` read, partial write, composition output, and the provenance map.
- [x] Frontend tests cover the three sections, the read-only merged view, and source colouring.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

None - can start immediately
