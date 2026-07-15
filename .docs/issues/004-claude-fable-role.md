Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 52–57)

## What to build

Add the Fable model role end to end for Claude Code and supported Claude Desktop versions without pulling in unrelated 3.16.5 usage or verification features. Present the agreed role order and preserve compatibility for providers that only have the original three roles.

## Acceptance criteria

- [ ] Claude provider editing displays Fable, Opus, Sonnet, and Haiku in that order.
- [ ] An explicit Fable value projects through the correct Claude environment/model mapping path.
- [ ] An unset Fable role falls back to Opus, then to the general default model.
- [ ] Fable detection and mapping accept dated aliases and the `[1M]` suffix without misclassifying another role.
- [ ] Claude Desktop routing supports Fable on version 1.12603.1 or later and keeps its existing behavior on unsupported versions.
- [ ] Existing providers with only Opus, Sonnet, and Haiku remain usable without migration edits.
- [ ] No Fable verification badge, unrelated usage feature, or other broad 3.16.5 module is introduced.
- [ ] Backend mapping tests and provider-form tests cover explicit mapping, both fallback levels, ordering, and `[1M]`.

## Blocked by

None - can start immediately
