Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 92–121 and 129–132, Codex/Gemini scope)

## What to build

Extend the proven profile model to Codex TOML and Gemini JSON, then convert the legacy single-slot common configuration into the three independent `default` profiles without carrying provider-owned or sensitive fields into shared state. Preserve each provider's effective behavior through format-correct composition and transactional current-Harness writes.

## Acceptance criteria

- [ ] Codex and Gemini each have a separate profile collection and cannot reference Claude or one another's profiles.
- [ ] Codex seeds an undeletable, immutable-name `default` profile containing valid empty TOML; Gemini seeds one containing `{}`.
- [ ] Shared lifecycle, naming, stable-reference, deletion, merge, detach, dirty-state, current-write, inactive-deferral, and rollback behavior matches the Claude tracer.
- [ ] Codex profiles parse and serialize TOML structurally; Gemini profiles parse and serialize the agreed JSON environment shape.
- [ ] Credentials, tokens, passwords, private keys, endpoints, model-provider definitions, Codex catalog data/pointer, and provider definitions are rejected recursively with field paths only.
- [ ] Token-count fields such as `*_TOKENS` are not rejected as credentials.
- [ ] Manually authored Codex top-level model/reasoning settings and Gemini `GEMINI_MODEL` can override provider base values.
- [ ] Automatic extraction continues to strip all allowed runtime-model fields so sharing them requires manual entry.
- [ ] Codex current-provider profile writes retain the atomic `auth.json`/`config.toml` contract.
- [ ] A legacy single slot is imported into the matching application's `default`; explicit enabled providers reference it and explicit disabled providers remain detached.
- [ ] Missing legacy enablement is inferred structurally only when the source provides enough evidence.
- [ ] Forbidden legacy fields are materialized into the bases of providers that used them, preserving effective behavior.
- [ ] Forbidden fields with no owning provider are omitted from Lite and reported by path only while the official source remains untouched.
- [ ] Integration tests cover both formats, model exceptions, false-positive secret patterns, legacy states, forbidden-field materialization, and transactional writes.

## Blocked by

- `003-codex-atomic-third-party-switching.md`
- `008-claude-common-config-profiles.md`
