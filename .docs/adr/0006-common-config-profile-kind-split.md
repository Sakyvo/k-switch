# ADR 0006: Common-Config Profile Split into Global and Provider Kinds

## Status

Accepted (2026-08-31)

## Context

Codex's `request_max_retries`/`stream_max_retries`/`stream_idle_timeout_ms` are `ModelProviderInfo` fields that only take effect inside `[model_providers.<id>]` tables. Writing them at the top level of `config.toml` is silently ignored by upstream Codex (no `deny_unknown_fields`). Users naturally want to share these retry/timeout policies across providers without duplicating them into every provider's routing table.

The existing common-config profile system (ADR 0003) has a single kind of profile that merges into the top-level common layer. This cannot express provider-scoped shared settings.

Additionally, two operational issues were reported:
1. The "looks like a credential" confirmation dialog (path-only warnings) was pure friction — users found it noisy and wanted it gone entirely.
2. The `default` profile was read-only in the provider form (per ADR 0003's "档案就地编辑权"), but users expected to edit it directly and have it persist to disk.

## Decision

### Profile kind split (Codex only)

`common_config_profiles` gains a `kind` column: `'global'` (existing behavior) or `'provider'` (new). Claude and Gemini are unchanged.

**Global profiles** merge into the top-level common layer as before.

**Provider profiles** contain only non-identity `ModelProviderInfo` keys (retry/timeout and future non-identity fields). Identity fields (`base_url`, `env_key`, `wire_api`, `requires_openai_auth`, `experimental_bearer_token`, `name`, `model_provider`, `model_providers`) are hard-rejected with an actionable message. Provider profiles merge into the active provider's `[model_providers.<active>]` table at switch/save time, with profile values overriding same-named routing keys.

Each Codex provider holds two profile slots: `common_config_profile_id` (global) and `provider_common_config_profile_id` (provider). Both default to `null` meaning "use the respective `default`".

The provider `default` profile (`codex-provider-default`) is a live disk view: its content is the non-identity keys of the currently active provider's `[model_providers.<active>]` table. Saving it writes back to that table.

### Credential warning removal

The `looks_like_credential` heuristic and the `warnings` branch of `ValidationOutcome` are removed entirely. Only hard errors remain: invalid syntax, routing-field violations, and embedded private-key material.

### Default profile editable in provider form

The `default` profile is no longer read-only in the provider form. Editing it there writes directly to disk (via `save_live_common_config` for global, `save_live_provider_common_config` for provider), making the provider form and the manager modal bidirectionally synced.

## Consequences

- **Positive**: Users can share retry/timeout policies across Codex providers without duplication. The UI no longer blocks saves with credential warnings. The provider form's common config is always editable and always persists.
- **Negative**: The schema migration (v12→v13) recreates the `common_config_profiles` table to change the UNIQUE constraint from `(app_type, name)` to `(app_type, kind, name)`. The provider-common merge adds a third conceptual layer to the effective-config composition (routing → provider-common → common → overlay), though physically the provider-common keys land inside the routing table.
- **Neutral**: Existing top-level retry keys in users' `config.toml` are left untouched (legal but inert). Users can migrate them to a provider profile manually.

## Alternatives considered

- **Fixed whitelist of three retry keys**: Rejected because upstream Codex may add new non-identity `ModelProviderInfo` fields; a denylist of identity fields is more future-proof.
- **Single slot with typed profiles**: Rejected because a provider needs both a global and a provider profile simultaneously.
- **Auto-migration of existing top-level retry keys**: Rejected per the "software doesn't arbitrate user intent" principle; existing content is left untouched.
