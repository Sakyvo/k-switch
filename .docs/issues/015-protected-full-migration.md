Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 29–49 and 128–132)

## What to build

Complete the protected one-time migration by mapping every agreed user-maintained configuration and credential type into the final Lite schema while excluding runtime records. Preserve common-config relationships, test targets, integrations, WebDAV connection policy, proxy policy, and application-managed OAuth accounts without writing Harness actual configuration or exposing secrets.

## Acceptance criteria

- [ ] Providers and unified providers retain names, order, notes, icons, endpoints, explicit runtime models, failover configuration, profile state, and existing model-test targets.
- [ ] MCP servers, Skills, supported settings, sorting, endpoint policy, and other agreed user-maintained integration data migrate logically.
- [ ] Usage history, request logs, health state, price/usage caches, proxy live backups, scan cursors, and other regenerable runtime records do not migrate.
- [ ] Legacy prompt-profile rows do not migrate; disk-backed prompt files remain untouched and become visible through the prompt editor.
- [ ] Legacy common-config content and enablement map into the three `default` profiles and stable references according to the approved migration rules.
- [ ] Forbidden legacy profile fields materialize into the bases of providers that used them; unowned forbidden values remain only in the official source and reports show paths only.
- [ ] Imported or migrated providers preserve source profile state and are not subjected to Lite's new-provider default policy.
- [ ] Codex credential normalization prefers `auth.OPENAI_API_KEY`, uses a known third-party `experimental_bearer_token` only when needed, and never converts OAuth tokens.
- [ ] A provider whose key cannot be recovered is retained with a needs-credential state and no guessed secret.
- [ ] CC Switch-managed Codex OAuth and Copilot accounts/default choices are parsed into Lite private storage without network refresh; migration origin drives the one-time independence warning.
- [ ] Harness-owned official login files are not copied, deleted, rewritten, or used as fallback for application-managed OAuth.
- [ ] A later Lite OAuth refresh failure marks only that Lite account for re-login and does not delete its provider.
- [ ] Proxy routes/policy migrate, running/takeover state and live backups reset, upstream default port 15721 maps to 15731, and custom ports remain unchanged.
- [ ] WebDAV connection/profile/enablement settings migrate, but remote root is Lite-owned and synchronization cannot start before migration commit.
- [ ] Migrated Codex menu mappings remain empty unless an explicitly supported Lite mapping exists in the normalized source; no mapping is guessed from live catalogs.
- [ ] The entire import remains atomic and leaves every Harness actual configuration unchanged on success or failure.
- [ ] Integration tests combine each official schema family with representative providers, profiles, credentials, OAuth, MCP, Skills, WebDAV, proxy settings, exclusions, malformed records, and rollback injection.
- [ ] Full-App tests present safe success summaries, needs-credential and OAuth-relogin states, omitted-field paths, and retry behavior without secret values.

## Blocked by

- `003-codex-atomic-third-party-switching.md`
- `007-disk-backed-global-prompts.md`
- `009-codex-gemini-common-config-profiles.md`
- `010-new-provider-profile-defaults.md`
- `011-provider-model-test-target.md`
- `012-proxy-takeover-ownership.md`
- `014-official-source-compatibility.md`
