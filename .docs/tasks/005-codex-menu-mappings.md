Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 58–69)

## What to build

Update new-only Codex defaults and add optional provider-scoped menu mappings from a displayed model name to the actual upstream model. Store the simplified mapping with the provider and project it into a Lite-owned Codex catalog for both proxy and direct Responses providers, without claiming to implement a global alias.

## Acceptance criteria

- [x] New custom Codex providers initialize runtime model `gpt-5.6-sol`.
- [x] Newly expanded Codex branches of unified providers initialize `gpt-5.6-sol`.
- [x] Existing, imported, and migrated provider models and deliberate built-in preset models are not rewritten.
- [x] A provider editor can add, order, edit, and remove display-name/actual-model pairs independently from other providers.
- [x] Mappings such as `gpt-5.6-sol → grok-4.5` and `gpt-5.5 → grok-4.3` generate menu entries whose requests use the right-hand model.
- [x] The first actual mapped model initializes the provider base model without preventing a later effective-profile override.
- [x] Direct Responses-compatible providers can use the generated catalog without enabling the local proxy.
- [x] Lite writes and removes only `cc-switch-lite-model-catalog.json` and its owned pointer; user-authored and upstream-owned catalogs remain untouched.
- [x] Empty mappings remove only Lite-owned projection state and do not erase a foreign catalog pointer.
- [x] The UI explains that Codex must restart to refresh `/model`.
- [x] Direct `codex -m <display-name>` behavior is unchanged and is not presented as mapped.
- [x] Integration tests cover provider isolation, catalog ownership, direct Responses mode, ordering, defaults, and switch/restore cycles.

## Blocked by

- `001-independent-lite-identity.md`
- `003-codex-atomic-third-party-switching.md`

## Verification

- `codex_model_catalog` integration tests cover ordered direct-mode projection, provider isolation across A/B/A switches, foreign-pointer refusal, Lite-only cleanup, unmapped-provider switching, and common-config runtime-model override.
- Frontend tests cover new custom and unified Codex defaults, add/order/edit/remove behavior, provider-private loading/saving, first-actual-model initialization, and retention of existing branches.
- Catalog ownership is tied to `cc-switch-lite-model-catalog.json`; tests prove empty mappings remove only Lite state and never replace or delete user/upstream catalog pointers.
- UI tests and locale/static checks cover the restart notice and describe mappings only as `/model` menu entries; no command-line `codex -m` interception or global alias path is introduced.
