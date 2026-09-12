Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 52–57)

## What to build

Add the Fable model role end to end for Claude Code and supported Claude Desktop versions without pulling in unrelated 3.16.5 usage or verification features. Present the agreed role order and preserve compatibility for providers that only have the original three roles.

## Acceptance criteria

- [x] Claude provider editing displays Fable, Opus, Sonnet, and Haiku in that order.
- [x] An explicit Fable value projects through the correct Claude environment/model mapping path.
- [x] An unset Fable role falls back to Opus, then to the general default model.
- [x] Fable detection and mapping accept dated aliases and the `[1M]` suffix without misclassifying another role.
- [x] Claude Desktop routing supports Fable on version 1.12603.1 or later and keeps its existing behavior on unsupported versions.
- [x] Existing providers with only Opus, Sonnet, and Haiku remain usable without migration edits.
- [x] No Fable verification badge, unrelated usage feature, or other broad 3.16.5 module is introduced.
- [x] Backend mapping tests and provider-form tests cover explicit mapping, both fallback levels, ordering, and `[1M]`.

## Blocked by

None - can start immediately

## Verification

- Backend model-mapper tests cover explicit dated/`[1M]` Fable aliases, Fable-to-Opus fallback, and Fable/Opus-to-general-default fallback without changing the other roles.
- Claude Desktop tests cover the 1.12603.1 boundary, newer and unknown versions, four-role ordering, direct/proxy routing, `[1M]` stripping, and compatibility projection for unsupported versions.
- Provider-form tests verify visible order Fable, Opus, Sonnet, Haiku and recognition of existing Fable routes; original preset/model regression suites remain green.
- Static scope checks find no Fable verification badge or unrelated 3.16.5 usage module in the Lite surface.
