Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 58–69)

## What to build

Update new-only Codex defaults and add optional provider-scoped menu mappings from a displayed model name to the actual upstream model. Store the simplified mapping with the provider and project it into a Lite-owned Codex catalog for both proxy and direct Responses providers, without claiming to implement a global alias.

## Acceptance criteria

- [ ] New custom Codex providers initialize runtime model `gpt-5.6-sol`.
- [ ] Newly expanded Codex branches of unified providers initialize `gpt-5.6-sol`.
- [ ] Existing, imported, and migrated provider models and deliberate built-in preset models are not rewritten.
- [ ] A provider editor can add, order, edit, and remove display-name/actual-model pairs independently from other providers.
- [ ] Mappings such as `gpt-5.6-sol → grok-4.5` and `gpt-5.5 → grok-4.3` generate menu entries whose requests use the right-hand model.
- [ ] The first actual mapped model initializes the provider base model without preventing a later effective-profile override.
- [ ] Direct Responses-compatible providers can use the generated catalog without enabling the local proxy.
- [ ] Lite writes and removes only `cc-switch-lite-model-catalog.json` and its owned pointer; user-authored and upstream-owned catalogs remain untouched.
- [ ] Empty mappings remove only Lite-owned projection state and do not erase a foreign catalog pointer.
- [ ] The UI explains that Codex must restart to refresh `/model`.
- [ ] Direct `codex -m <display-name>` behavior is unchanged and is not presented as mapped.
- [ ] Integration tests cover provider isolation, catalog ownership, direct Responses mode, ordering, defaults, and switch/restore cycles.

## Blocked by

- `001-independent-lite-identity.md`
- `003-codex-atomic-third-party-switching.md`
