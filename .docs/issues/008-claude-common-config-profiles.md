Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 91 and 95–121, Claude scope)

## What to build

Deliver the first complete named common-config profile path for Claude. Persist stable profiles and provider references, manage them inside the provider workflow, derive effective configuration from provider base plus profile, materialize on detach, and coordinate current Harness writes with database changes as a profile save transaction.

## Acceptance criteria

- [ ] Claude has an independent profile collection with stable IDs and a `default` profile containing `includeCoAuthoredBy: false`.
- [ ] The `default` profile cannot be renamed or deleted.
- [ ] New names use `new-config`, then numeric suffixes on case-insensitive collision; all names are case-insensitively unique within Claude.
- [ ] A Claude provider references one stable profile ID or explicitly uses none, and profile rename preserves references.
- [ ] Deletion is refused while a provider or new-provider policy references the profile.
- [ ] Provider base configuration remains separate from the reference; effective configuration recursively merges objects and replaces profile scalars/arrays.
- [ ] Removing a profile field reveals the provider base value, and `null` remains a literal value rather than a delete instruction.
- [ ] Claude credentials, endpoints, provider definitions, and private-key material are rejected by field path without echoing values.
- [ ] Manually authored Claude general/Fable/Opus/Sonnet/Haiku model fields may override base; automatic extraction strips model fields.
- [ ] Detaching materializes the current effective configuration into provider base before clearing the reference.
- [ ] Switching A directly to B recomputes base plus B; detach-then-select preserves A only through explicit materialization.
- [ ] Profile editor save and outer provider form save have independent dirty states and exit warnings.
- [ ] Saving a profile used by the current Claude provider updates database and live Harness all-or-nothing; injected failure restores both and leaves the draft dirty.
- [ ] Inactive providers are not written immediately and derive the new effective configuration on their next switch.
- [ ] Rust integration and React workflow tests cover lifecycle, merge, validation, detach, rename/delete guards, current write, inactive deferral, and rollback.

## Blocked by

None - can start immediately
