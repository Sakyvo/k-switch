Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 122–128)

## What to build

Add the instance-wide creation policy for common-config profile references and apply it consistently to every true Claude, Codex, and Gemini provider creation path. Keep the policy prospective: duplication, migration, and import must preserve source relationships instead of being reinitialized.

## Acceptance criteria

- [x] One global “use a common-config profile for new providers” switch exists and defaults enabled.
- [x] Claude, Codex, and Gemini each have a default-profile selector initially pointing to their own `default` profile.
- [x] A selected default profile cannot be deleted while referenced by the creation policy.
- [x] Form-created, preset-created, deep-link-created, and unified-provider-expanded providers receive the policy's current profile reference.
- [x] When the global switch is disabled, newly created providers explicitly receive no profile.
- [x] Duplicating a provider retains the source provider's profile reference regardless of current global policy.
- [x] Existing providers are not changed when the switch or a selector changes.
- [x] Imported and officially migrated providers preserve their source common-config state rather than receiving Lite's creation default.
- [x] Creating a profile does not silently change the provider currently being edited.
- [x] Chinese, English, and Japanese settings and provider-form copy distinguish creation defaults from existing-provider state.
- [x] Integration tests exercise every creation path plus duplicate/import preservation and non-retroactivity.

## Blocked by

- `008-claude-common-config-profiles.md`
- `009-codex-gemini-common-config-profiles.md`
