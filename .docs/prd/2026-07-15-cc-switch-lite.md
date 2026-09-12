# CC Switch Lite 1.0.0

## Problem Statement

CC Switch 3.16.5 changed Codex third-party credential handling so that API keys can be kept in `experimental_bearer_token` while the Harness-owned `auth.json` remains untouched. In the target workflow this makes the core provider switch ineffective because Codex must receive the selected third-party key through `auth.json`. CC Switch 3.15.0 still performs the required atomic `auth.json` and `config.toml` switch, but it lacks newer model roles and has several data-safety and usability problems.

The existing prompt manager keeps a database copy that can silently overwrite newer edits made directly to a Harness prompt file. The single common-config slot cannot represent different reusable configurations, while disabling it can remove a large part of a provider's effective settings. Model tests often ignore an explicitly entered special-provider model, tray left-click behavior is inflexible, and current Codex model defaults and Claude model roles are outdated for the intended users.

Users need a smaller, stable distribution that fixes these specific workflows without adopting the wider 3.16.5 feature expansion. It must coexist with upstream CC Switch, migrate supported upstream configurations without exposing credentials, retain the proven 3.15.0 Codex write behavior, and avoid changing modules outside the agreed scope.

## Solution

Ship CC Switch Lite as an independent desktop product based on CC Switch 3.15.0, starting at Lite version 1.0.0. Selectively backport only the Fable model role, Codex menu catalog support, and relevant sensitive-field detection from 3.16.5. Keep 3.15.0's atomic Codex credential switch and do not adopt the preserve-official-login projection.

Give Lite its own application identity, private database and support files, generated Codex catalog, WebDAV namespace, local proxy port, deep-link scheme, autostart entry, Claude Desktop profile, and release version. Lite and upstream remain intentionally connected only through the Harness actual configuration that both products manage; ordinary writes use last-writer-wins behavior, while proxy takeover uses explicit ownership protection.

On an empty Lite instance, offer either a protected one-time migration from a supported official data source or an explicit fresh start. Import a stable, read-only logical snapshot into the Lite schema without temporary plaintext artifacts, without writing any Harness actual configuration, and without importing regenerable runtime records.

Replace database-backed prompt profiles with a single-file editor for each already-supported Harness. Replace the single common-config slot with named common-config profiles referenced by providers and composed with provider base configuration into effective configuration. Make profile saves and current Harness updates transactional. Add provider-scoped model test targets, configurable tray left-click behavior, current model defaults, Fable support, and optional Codex menu mappings. Remove marketing displays while retaining functional provider presets, API-key links, safety notices, upstream attribution, and the MIT license.

## User Stories

1. As an existing CC Switch user, I want to install CC Switch Lite beside the official application, so that I can evaluate or use Lite without uninstalling upstream.
2. As a Lite user, I want Lite records and settings stored independently from the official instance, so that changes in one database do not silently mutate the other.
3. As a Harness user, I want both applications to manage the same Harness actual configuration, so that the provider selected by the last explicit ordinary operation is the one my Harness uses.
4. As a Lite user, I want the product to begin at version 1.0.0, so that Lite can evolve independently from upstream release numbers.
5. As a maintainer, I want the upstream 3.15.0 base recorded separately from the Lite version, so that selective backports do not imply a wholesale upstream upgrade.
6. As a desktop user, I want Lite to have distinct installation, process, data, deep-link, autostart, tray, and profile identities, so that it can coexist predictably with official CC Switch.
7. As a Codex user, I want Lite's generated menu catalog to use a Lite-owned filename, so that official CC Switch cannot overwrite it merely by managing its own catalog.
8. As a WebDAV user, I want Lite cloud snapshots in a Lite-owned namespace, so that they cannot replace official CC Switch snapshots.
9. As a proxy user, I want Lite's default proxy to use port 15731, so that it does not collide with the upstream default port 15721.
10. As a desktop user, I want the Lite icon to use the approved Lite brand icon (a red/orange/amber starburst), so that I can distinguish the applications at a glance.
11. As a macOS user, I want the status-bar icon to remain a valid monochrome template, so that it follows platform behavior even though color cannot distinguish it there.
12. As a user, I want the tray tooltip and visible product text to say CC Switch Lite, so that the running application is unambiguous.
13. As a security-conscious user, I want automatic updates disabled until Lite owns a release endpoint and signing key, so that it never consumes upstream binaries under the Lite identity.
14. As a desktop user, I want Lite to retain Windows, macOS, and Linux support, so that the fork does not narrow the existing desktop audience.
15. As a Chinese, English, or Japanese user, I want every new Lite workflow localized in the existing three languages, so that the interface remains internally consistent.
16. As a new Lite user with official data, I want a first-run choice between protected migration and fresh start, so that data movement is explicit.
17. As a user without official data, I want to enter the main application directly, so that I do not see a meaningless migration or welcome promotion.
18. As a user who chooses fresh start, I want that choice persisted, so that Lite does not repeatedly ask me to migrate.
19. As a user whose migration fails, I want Lite to remain an empty instance and offer retry, so that a failure is not mistaken for fresh start.
20. As a user, I want built-in presets and automatically generated defaults excluded from the empty-instance test, so that they do not suppress first-run migration.
21. As a user with multiple official data sources, I want to choose exactly one source, so that Lite does not invent an unsafe merge.
22. As a user with an official SQLite database from schema v1 through v11, I want a supported logical migration, so that official configurations survive version differences.
23. As a user with the legacy `config.json` format, I want it recognized as a supported source, so that older official installations can migrate.
24. As a user with an unknown future official schema, I want Lite to refuse it read-only with a clear message, so that it does not guess at credential-bearing fields.
25. As a user, I want migration to read a stable snapshot even if the official application is idle but open, so that I do not have to close it preemptively.
26. As a user, I want the entire migration rolled back if any source changes while it is read, so that the Lite instance never contains a cross-file mixed snapshot.
27. As a security-conscious user, I want migration to avoid plaintext intermediate files, so that credentials are not duplicated into exports or staging artifacts.
28. As a security-conscious user, I want keys and tokens excluded from UI messages, logs, and errors, so that troubleshooting does not leak them.
29. As a user, I want all supported providers and unified providers migrated with their names, ordering, notes, icons, endpoints, and explicit configurations, so that the provider library remains recognizable.
30. As a user, I want current provider selections migrated, so that Lite reflects how the official instance was organized.
31. As a cautious user, I want migration to leave every Harness actual configuration untouched, so that merely opening Lite cannot overwrite an external edit.
32. As a user whose migrated selection differs from disk, I want a non-sensitive status indication rather than automatic correction, so that I remain in control of the next write.
33. As a user, I want MCP servers, Skills, endpoint configuration, sorting, failover policy, common-config state, and supported application settings migrated, so that the usable setup survives.
34. As a user, I want usage history, health records, request logs, price caches, proxy live backups, scan cursors, and other runtime records excluded, so that migration stays small and deterministic.
35. As a proxy user, I want proxy routes, retries, timeouts, pricing, and failover configuration migrated, so that policy survives without reviving runtime takeover.
36. As a proxy user, I want proxy-running and per-Harness takeover flags reset during migration, so that Lite does not claim another instance's live configuration.
37. As a proxy user with the upstream default port, I want it mapped from 15721 to 15731 during migration, so that Lite uses its independent default.
38. As a proxy user with a custom port, I want that port retained, so that deliberate network configuration is not silently rewritten.
39. As a WebDAV user, I want connection credentials, profile, and enablement settings migrated, so that Lite can continue syncing after the migration commits.
40. As a WebDAV user, I want synchronization delayed until migration succeeds and redirected to `cc-switch-lite-sync`, so that no official cloud snapshot is touched.
41. As a Codex third-party user, I want `auth.OPENAI_API_KEY` preferred during migration, so that existing valid provider credentials remain authoritative.
42. As a Codex third-party user, I want a known `experimental_bearer_token` recovered into the provider API-key form when no API key exists, so that 3.16.5 providers can work with Lite's 3.15.0 write model.
43. As an OAuth user, I want OAuth tokens never converted into third-party API keys, so that authentication types cannot be confused.
44. As a user with an unrecoverable provider credential, I want the provider retained and marked as requiring a key, so that non-secret configuration is not discarded.
45. As a user of CC Switch-managed Codex OAuth or Copilot accounts, I want those accounts and default selections migrated directly into Lite private storage, so that dependent providers are retained.
46. As an OAuth user, I want migration to avoid network refresh or validation, so that a read-only import cannot rotate or revoke credentials.
47. As an OAuth user, I want imported accounts to evolve independently after migration, so that Lite never writes refreshed credentials back into the official instance.
48. As an OAuth user whose Lite refresh fails, I want only the Lite account marked for re-login, so that no Harness or official credential is substituted or modified.
49. As a Harness user, I want Harness-owned official login files left in place and not copied into Lite storage, so that official login remains owned by the Harness.
50. As a Codex user, I want provider switches to continue writing both `auth.json` and `config.toml` atomically, so that a third-party API key becomes effective.
51. As a Codex user, I do not want the 3.16.5 preserve-official-login projection, so that the key is not hidden only in `experimental_bearer_token`.
52. As a Claude user, I want Fable available as a fourth model role, so that current Claude routing can target it directly.
53. As a Claude user, I want the role order Fable, Opus, Sonnet, Haiku, so that the editor matches my expected hierarchy.
54. As a Claude user without an explicit Fable model, I want Fable requests to fall back to Opus and then the general default model, so that older providers remain usable.
55. As a Claude user, I want Fable role matching to support the `[1M]` suffix, so that long-context routes still map correctly.
56. As a Claude Desktop user on version 1.12603.1 or later, I want the Fable route supported there too, so that desktop routing matches Claude Code.
57. As a Lite user, I do not want Fable verification badges or unrelated usage additions, so that the backport remains narrow.
58. As a Codex user creating a custom provider, I want `gpt-5.6-sol` as the initial runtime model, so that new configurations do not start on the old default.
59. As a user creating a unified provider, I want its new Codex branch to begin with `gpt-5.6-sol`, so that unified creation follows the same default.
60. As a user with existing or migrated providers, I want their explicit runtime models left unchanged, so that a new default is not a bulk rewrite.
61. As a user of built-in provider presets with deliberate model values, I want those values retained, so that unrelated presets do not drift.
62. As a Codex user, I want an optional provider-scoped menu mapping from a display name to an actual upstream model, so that `/model` can present familiar names for non-OpenAI models.
63. As a Codex user, I want mappings such as `gpt-5.6-sol` to `grok-4.5` and `gpt-5.5` to `grok-4.3`, so that the displayed choice and sent model can differ.
64. As a Codex user, I want the first actual mapped model to initialize the provider base default, so that the menu and initial request align.
65. As a Codex user, I want each provider to own its own mapping and migrated providers to start without a new mapping, so that mappings are never guessed.
66. As a Codex user, I want Responses-compatible direct providers to use the generated catalog without requiring the local proxy, so that mapping works in direct mode.
67. As a Codex user, I want the generated catalog pointer and file managed only when Lite owns them, so that user-authored catalogs are not simplified or deleted.
68. As a Codex user, I want to be told that Codex must restart after a mapping edit, so that I understand when the menu refreshes.
69. As a Codex user, I want `codex -m <display-name>` left untouched, so that menu mapping is not misrepresented as a global command-line alias.
70. As a tray user, I want left-click to show the shortcut menu by default, so that upstream behavior remains the default.
71. As a tray user, I want a device setting that makes left-click show and focus the main window, so that I can skip the shortcut popup.
72. As a tray user, I want left-click to focus an already visible window rather than hide it, so that the action is predictable.
73. As a tray user, I want right-click always to show the shortcut menu, so that the menu remains accessible in either mode.
74. As a Windows or macOS user, I want tray behavior changes to apply immediately, so that no restart is needed.
75. As a Linux user, I want the unsupported tray option hidden and existing behavior retained, so that the UI does not promise an unavailable platform capability.
76. As a Claude Code user, I want Lite to edit the actual global `CLAUDE.md`, so that Claude and external editors see the same content.
77. As a Codex user, I want Lite to edit the actual global `AGENTS.md`, so that Codex and external editors see the same content.
78. As a Gemini CLI user, I want Lite to edit the actual global `GEMINI.md`, so that Gemini and external editors see the same content.
79. As an OpenCode, OpenClaw, or Hermes user, I want Lite to edit that Harness's existing `AGENTS.md`, so that all six supported prompt integrations follow one model.
80. As a Claude Desktop user, I do not want a new prompt editor for an unsupported file, so that Lite does not expand scope without a Harness contract.
81. As a prompt user, I want exactly one editor showing disk content, so that there is no stale database profile to select or enable.
82. As a prompt user, I want an absent regular file shown as empty and created only when I save, so that first use is straightforward.
83. As a prompt user, I want save to preserve leading and trailing whitespace, so that Markdown content is not normalized unexpectedly.
84. As a prompt user, I want an external file modification to refresh the open editor in real time, so that Lite always reflects the Harness source of truth.
85. As a prompt user, I want the disk version to replace unsaved Lite input after an external modification, so that source-of-truth precedence is unambiguous.
86. As a prompt user, I want an unsaved-exit warning when leaving the editor or application, so that ordinary local edits are not discarded accidentally.
87. As a dotfiles user, I want reads, watches, and saves to follow symbolic-link targets, so that Lite does not break my managed links.
88. As a dotfiles user with a broken or inaccessible link, I want save refused with a path-only error, so that Lite does not replace it with a regular file.
89. As a prompt user, I want legacy prompt rows ignored but not destructively deleted, so that migration is reversible at the source-data level.
90. As a deep-link user, I want prompt-resource imports rejected as unsupported while other deep links continue working, so that removed prompt-profile semantics cannot re-enter through another path.
91. As a Claude provider user, I want multiple named common-config profiles scoped to Claude, so that reusable Claude settings do not affect other formats.
92. As a Codex provider user, I want a separate set of TOML common-config profiles, so that Codex sharing remains format-correct.
93. As a Gemini provider user, I want a separate set of JSON common-config profiles, so that Gemini sharing remains format-correct.
94. As an OpenCode, OpenClaw, Hermes, or Claude Desktop user, I do not want common-config profiles added there, so that unrequested modules remain unchanged.
95. As a user, I want each provider to reference one stable profile ID or explicitly use none, so that profile renames do not break relationships.
96. As a user, I want every application to have an immutable-name `default` profile that cannot be deleted, so that new-provider policy always has a valid anchor.
97. As a user, I want new profiles named `new-config`, `new-config-2`, and so on when names collide case-insensitively, so that creation is deterministic.
98. As a user, I want profile names unique per application without case sensitivity, so that visually duplicate choices cannot exist.
99. As a user, I want deletion blocked while a profile is referenced by a provider or selected as a new-provider default, so that references cannot dangle.
100. As a user, I want the fresh Claude `default` profile to contain `includeCoAuthoredBy: false`, so that Lite preserves the agreed default behavior.
101. As a user, I want the fresh Codex `default` profile to be valid empty TOML, so that it adds nothing until edited.
102. As a user, I want the fresh Gemini `default` profile to contain an empty JSON object, so that it adds nothing until edited.
103. As a provider user, I want provider base configuration stored separately from the profile reference, so that shared and provider-owned settings have clear ownership.
104. As a provider user, I want effective configuration derived from base plus the referenced profile, so that only the composed result reaches the Harness.
105. As a provider user, I want objects merged recursively and profile scalars and arrays to replace base values, so that composition is predictable across formats.
106. As a provider user, I want removing a field from a profile to reveal the base value, so that profile edits do not delete provider-owned data.
107. As a provider user, I want `null` treated as a literal configuration value rather than a delete instruction, so that the merge has no hidden syntax.
108. As a provider user, I want credentials, tokens, secrets, passwords, private keys, endpoints, provider definitions, and Codex menu mappings rejected from profiles, so that shared profiles cannot leak provider ownership or secrets.
109. As a profile editor, I want rejected sensitive fields reported by field path without value, so that I can fix the profile safely.
110. As a profile editor, I want `*_TOKENS` count fields not mistaken for credentials, so that legitimate numeric settings remain usable.
111. As a profile editor, I want manually authored Claude role models, Codex model and reasoning settings, and Gemini `GEMINI_MODEL` allowed to override provider base values, so that shared runtime-model policy is possible.
112. As a profile editor, I want automatic extraction to strip model fields, so that models are shared only after deliberate manual entry.
113. As a provider user, I want turning off a profile to materialize the current effective configuration into the provider base before detaching, so that settings do not disappear.
114. As a provider user, I want switching from profile A to B to recompute base plus B, so that references do not accumulate invisible fields.
115. As a provider user, I want to detach and materialize A before choosing B when I deliberately want to retain A's contributions, so that the preservation workflow is explicit.
116. As a profile editor, I want profile save to be independent from an outer provider form draft, so that reusable configuration has its own transaction.
117. As a profile editor, I want an unsaved-exit warning, so that closing the profile editor does not discard work silently.
118. As a provider editor, I want its own unsaved-exit warning independent of the profile editor, so that the two drafts cannot mask each other.
119. As a user editing a profile referenced by the current provider, I want the profile record and Harness actual configuration updated all-or-nothing, so that UI and disk cannot diverge.
120. As a user editing a profile referenced only by inactive providers, I want those providers to derive the new result on their next switch, so that unnecessary Harness writes are avoided.
121. As a user, I want any profile save or reference-change failure to restore both Lite data and Harness files while keeping my draft unsaved, so that recovery is explicit.
122. As a user, I want one global switch controlling whether newly created Claude, Codex, and Gemini providers receive a profile, so that creation policy is easy to manage.
123. As a user, I want the new-provider profile switch enabled by default, so that new providers initially use shared defaults.
124. As a user, I want a separate default-profile selector for Claude, Codex, and Gemini, each initially pointing to that application's `default`, so that formats remain independent.
125. As a user, I want changes to new-provider defaults to affect only future creations, so that existing providers do not move unexpectedly.
126. As a user creating a provider from a form, preset, deep link, or unified-provider expansion, I want the current new-provider policy applied, so that all true creation paths behave consistently.
127. As a user duplicating a provider, I want the copy to retain the source profile reference, so that duplication preserves behavior.
128. As a user importing or migrating existing providers, I want their prior common-config state preserved rather than replaced by Lite defaults, so that migration is faithful.
129. As a user migrating the legacy single slot, I want its content imported into each application's `default` profile and enabled providers to reference it, so that current effective behavior survives.
130. As a user migrating a disabled legacy slot, I want the provider to remain detached, so that migration does not opt it into sharing.
131. As a user migrating legacy common config with forbidden fields, I want those fields materialized into the bases of providers that used them, so that behavior survives without polluting profiles.
132. As a user migrating forbidden fields with no provider that can own them, I want only their paths reported and their values left in the read-only official source, so that Lite does not create an unsafe orphan secret.
133. As a provider user, I want a visible model test target in every provider editor, so that special upstream models can be tested explicitly.
134. As a provider user, I want a blank model test target to use only the application's global model-test value, so that fallback is deterministic.
135. As a provider user, I want an entered actual upstream model ID to have highest priority, so that GLM-only and similar providers can be tested.
136. As a provider user, I do not want runtime models, profile models, or Codex menu display names consulted by model tests, so that test selection cannot drift implicitly.
137. As a user, I want single-provider and batch tests to resolve the model identically, so that the same provider cannot pass one path and fail another because of selection logic.
138. As a user, I want the old `testConfig.testModel` value migrated into the new semantics, so that existing explicit targets survive.
139. As a user, I want the separate-test-config switch to continue controlling timeout, prompt, threshold, and retry only, so that model target is always available.
140. As a Codex user, I want the global default test target to be `gpt-5.6-sol@low`, so that new tests use the agreed current default.
141. As a user, I want request construction, adapters, retries, streaming checks, and success criteria otherwise unchanged, so that this feature does not rewrite the proven testing core.
142. As a user, I want the first-run promotional welcome removed, so that Lite opens directly into useful work or the required migration decision.
143. As a provider user, I want partner stars and promotional offer cards removed, so that provider configuration stays utilitarian.
144. As a provider user, I want provider presets and API-key acquisition links retained, including upstream referral URLs, so that configuration remains convenient without extra promotion panels.
145. As a user, I want a compact About view with Lite version, upstream base, MIT attribution, environment diagnostics, and necessary paths, so that operational information remains available.
146. As a user, I want upstream website, release-note, and update controls removed until Lite owns equivalent endpoints, so that links cannot misrepresent product ownership.
147. As a user, I want migration, proxy, WebDAV, model-test, and other safety notices retained, so that marketing removal cannot hide operational risk.
148. As an upstream author or user, I want the original copyright, repository attribution, and MIT license retained, so that the fork is transparent and compliant.
149. As a maintainer, I want modules not named in this PRD left behaviorally unchanged, so that Lite remains a focused stability distribution.
150. As a proxy user, I want Lite takeover to carry a Lite-specific ownership marker per Harness, so that local proxy state can be attributed safely.
151. As a proxy user, I want Lite to refuse takeover when another local proxy already owns the Harness, so that it cannot back up and persist another instance's placeholders as credentials.
152. As a proxy user, I want Lite to restore a takeover backup only while disk still points to Lite's address and marker, so that stopping Lite cannot overwrite a newer owner.
153. As a proxy user, I want lost ownership to clear only Lite's runtime state and sensitive backup, so that the current Harness actual configuration remains untouched.
154. As a proxy user editing the current provider or profile during Lite-owned takeover, I want the proxy route to remain active while its restore state is updated, so that a normal configuration edit does not break takeover.
155. As a Codex user, I want an always-visible editable global default model beside the provider model field, so that leaving the provider model blank has an explicit result.
156. As a Codex user, I want that global default to start at `gpt-5.6-sol`, offer `gpt-5.6-sol`, `gpt-5.5`, and `gpt-5.4`, and accept any nonblank manual value, so that common choices stay quick without restricting custom upstream models.
157. As a Codex user, I want model priority to be common-config profile, provider, then global default, so that explicit local choices always win.
158. As a Codex user, I want fixed global-default choices saved immediately and manual values saved on blur or Enter, with Escape and failed saves restoring the persisted value, so that inline editing is predictable.
159. As a Codex user, I want changing the global default to update the current Harness configuration immediately only when it depends on that fallback, so that explicit provider and profile models are not rewritten.
160. As a Codex user, I want a failed global-default update to restore the setting plus `auth.json` and `config.toml`, so that the two-file Codex contract remains atomic.
161. As a Codex user, I want “Get model list” to keep changing only the provider model field, so that discovery cannot silently alter the global fallback.
162. As a returning Lite user whose local migration state is already resolved, I want startup to skip the visible migration-discovery state, so that migration checking behaves as first-run onboarding rather than a recurring dialog.

## Implementation Decisions

- The implementation baseline is upstream 3.15.0. Backports from 3.16.5 are limited to the Fable role path, Codex generated model catalog path, and generalized sensitive-field recognition needed by common-config profiles.
- The Codex provider switch retains 3.15.0's atomic two-file write and rollback behavior. The 3.16.5 preserve-official-login projection is not brought into Lite.
- Product identity is centralized and changed consistently: product name `CC Switch Lite`, semantic version `1.0.0`, Tauri identifier `com.ccswitch.lite`, data directory `~/.cc-switch-lite`, database `cc-switch-lite.db`, deep-link scheme `ccswitch-lite://`, default proxy port `15731`, WebDAV root `cc-switch-lite-sync`, and generated catalog `cc-switch-lite-model-catalog.json`.
- Autostart registration, single-instance identity, tray identity, logs, local-storage keys, installer metadata, Claude Desktop profile ID/name, and generated filenames use Lite-owned identities. Harness paths remain the real Harness paths.
- Automatic update checks, upstream update endpoints, release controls, and updater-driven install actions are disabled or removed until Lite has a release endpoint and signing key.
- The icon is generated from one approved Lite master asset (`assets/branding/cc-switch-lite-master.png`) to every platform size; the colored assets use the red/orange/amber starburst. macOS keeps a monochrome status template.
- The startup coordinator determines empty-instance and migration state before live imports, default provider seeding, default Skill repository creation, prompt initialization, WebDAV worker startup, common-config initialization, proxy recovery, or any operation capable of writing Harness actual configuration.
- Migration presents supported official data sources only when the Lite instance is empty. A persisted onboarding state distinguishes pending migration, completed migration, and explicit fresh start.
- The official migration reader is separate from Lite schema migration. It recognizes official SQLite schema v1 through v11 and legacy `config.json`, rejects future schemas, and maps records logically into the current Lite schema instead of copying a database file.
- Migration reads SQLite inside a stable read transaction and fingerprints external settings, OAuth stores, and Skill inputs before and after reading. Any source change aborts and rolls back the entire Lite destination.
- Sensitive migration values remain in memory until written to their final Lite-owned storage. No SQL dump, JSON export, or other plaintext migration staging file is created. Errors and structured migration reports contain only safe metadata and field paths.
- Migrated providers include provider and unified-provider configuration, current selections, ordering, endpoints, notes, icons, failover policy, common-config state, MCP, Skills, supported settings, and application-managed OAuth accounts. Runtime records are excluded.
- Migration does not write Harness actual configuration. A safe comparison may report that a migrated current selection differs from disk, but only a later explicit switch, save, or takeover can write.
- Codex third-party credential normalization uses `auth.OPENAI_API_KEY` first and a known third-party `experimental_bearer_token` only when the API key is absent. OAuth-shaped values are never converted. Missing credentials produce a retained provider with a needs-credential state.
- Application-managed Codex OAuth and Copilot stores are parsed and serialized directly into Lite storage without network access. Imported account metadata records migration origin for a one-time independence warning. Refresh failure marks only the Lite account for re-login.
- Harness official login files remain in their existing locations and are neither copied nor treated as application-managed OAuth stores.
- WebDAV connection and enablement settings migrate, but the remote root is Lite-owned and the worker cannot start before migration commit. Lite database compatibility/version metadata is independent from upstream.
- Proxy policy migrates while running/takeover flags and live backups do not. Upstream default port 15721 becomes 15731; custom ports remain unchanged. A later bind failure occurs before any Harness file is changed.
- Proxy takeover uses a Lite-specific marker and verifies ownership per Harness. Lite refuses takeover when another local proxy owns the target. Restore runs only while disk still points to Lite's address and marker; lost ownership clears Lite state and sensitive backups without writing disk.
- Claude's model mapper and Claude Desktop route model gain `ANTHROPIC_DEFAULT_FABLE_MODEL`. UI role order is Fable, Opus, Sonnet, Haiku. Fable falls back to Opus then the general default and recognizes `[1M]`. Claude Desktop Fable support requires 1.12603.1 or later.
- New custom Codex and new unified-provider Codex configurations initialize runtime model `gpt-5.6-sol`. The global Codex test target initializes to `gpt-5.6-sol@low`. Existing providers, migrated providers, and explicit built-in preset models are not rewritten.
- The Codex global default model is Lite-owned state initialized to `gpt-5.6-sol`. Effective top-level model precedence is common-config profile, provider base, then global default. The fallback is projected only into effective/live configuration and stripped during provider backfill so it does not become provider-owned state.
- Changing the Codex global default rewrites the current live pair only when its effective configuration changes. Ordinary writes and Lite-owned proxy takeover updates use the existing atomic transaction and restore the setting, live pair, and takeover backup on failure. Official migration never imports this Lite-owned setting.
- Startup performs a database-only migration preflight first. Official-source discovery and its visible loading state run only for an empty unresolved Lite instance; completed migration, explicit fresh start, and nonempty returning instances bypass discovery.
- Codex menu mappings are stored as provider-private database state and projected to a Lite-owned `model_catalog_json` file on an explicit provider write. The first actual model initializes the provider base model; a common-config profile may subsequently override the effective top-level model.
- Model catalog ownership is identified by Lite's generated filename. User-authored catalogs and upstream-owned catalogs are not parsed as Lite state, overwritten, or removed. Mapping edits communicate the Codex restart requirement and never implement command-line alias rewriting.
- The tray left-click setting is device-local and defaults to menu display. Windows and macOS apply it immediately through the runtime tray API. When disabled, left-click shows and focuses the main window; right-click always opens the menu. Linux hides the unsupported setting.
- Prompt profile CRUD, enablement, import, prompt table reads, and prompt deep-link import are removed from active behavior. Legacy prompt rows remain untouched and unused.
- The prompt API exposes read, save, and watch/unwatch behavior for the six existing global prompt files. Backend file events identify the Harness and current path without carrying sensitive unrelated content.
- Prompt save preserves the exact editor string, including leading/trailing whitespace. A missing regular path is created on save. External deletion refreshes the editor to empty.
- Prompt watching follows symbolic links and handles target replacement or link retargeting. Save atomically updates the resolved target without replacing the link. Broken/inaccessible links fail closed with a path-only error.
- The frontend prompt view is a single editor with explicit save and dirty state. Disk-change events replace the draft immediately because disk has priority. View changes and app/window exit prompt when a dirty draft remains, except when the draft has already been replaced by a disk event.
- `resource=prompt` deep links return an explicit unsupported result; other deep-link resources retain existing behavior.
- A normalized common-config profile table stores stable ID, application, case-insensitive unique name, content, and timestamps. Providers store a nullable stable profile reference separately from provider base configuration.
- Claude, Codex, and Gemini each seed an immutable-name, undeletable `default` profile. Initial contents are `{ "includeCoAuthoredBy": false }`, empty TOML, and `{}` respectively. Other applications do not gain profiles.
- Profile creation generates `new-config`, then numeric suffixes on case-insensitive collision. Rename preserves ID. Delete is rejected while a provider or new-provider default references the profile.
- Effective configuration is derived, not persisted as a second mutable provider copy. Object fields merge recursively; profile scalar and array values replace base values; absence reveals base; `null` is literal.
- Profile validation parses the correct application format and recursively rejects credentials, endpoints, provider definitions, model-provider definitions, Codex catalog/pointer data, and private-key material. Pattern matching does not reject token-count fields such as `*_TOKENS`. Errors report field paths only.
- Explicit runtime-model fields are the allowed exception: Claude general/Fable/Opus/Sonnet/Haiku model fields, Codex top-level model and reasoning settings, and Gemini `GEMINI_MODEL` can be profile-owned. Automatic extraction continues to strip model fields.
- Detaching a profile computes current effective configuration, writes it into provider base, and clears the reference in one transaction. Switching directly from profile A to B recomputes base plus B; detach-then-select is the explicit preservation path.
- Profile editor save and outer provider form save are separate transactions and maintain independent dirty-state exit warnings. Creating a profile does not automatically change the provider form reference.
- A profile save or provider reference change affecting the current provider coordinates database changes and atomic Harness writes as an all-or-nothing operation with restoration on failure. Inactive providers are not written until their next switch.
- If Lite proxy takeover owns the current Harness, a profile/provider update preserves takeover fields and updates the provider/restore state rather than breaking the owned proxy route.
- The new-provider common-config policy is persisted as one enabled-by-default global switch plus one default profile ID per Claude, Codex, and Gemini. It applies to form, preset, deep-link, and unified-provider creation paths only. Duplicate retains source; migration/import retains prior state.
- Legacy single-slot common config migrates into each application's `default` profile. Explicit enabled state becomes a reference; explicit disabled state becomes none; missing state may be inferred structurally. Forbidden legacy fields are materialized into the bases of providers that used them; unowned forbidden paths are reported without importing values.
- Provider model test target remains compatible with the stored `testConfig.testModel` field but receives new resolution semantics. It is always visible, blank means global only, and a nonblank actual upstream model ID has highest priority for single and batch tests.
- The separate test-config switch controls timeout, test prompt, thresholds, and retry only. Runtime models, profile models, and Codex menu display names do not participate in model-test resolution. Request construction, protocol adaptation, retries, streaming, and result criteria remain unchanged.
- Marketing removal deletes the promotional first-run welcome, partner badges, discount copy panels, product website/release/update controls, and promotional About composition. Functional provider presets, API-key URLs including existing referral parameters, safety notices, and upstream attribution remain.
- The compact About view exposes Lite version, upstream 3.15.0 base, MIT/license and repository attribution, environment diagnostics, and necessary local paths. It does not present a Lite website or update action until those exist.
- New user-facing strings are supplied in Chinese, English, and Japanese. No 3.16.5 language expansion is backported.

## Testing Decisions

- Tests assert externally observable state: database records, final Harness files, emitted safe events, visible controls/messages, and rollback results. They do not assert private helper calls or internal merge traversal.
- The primary automated seam is the existing Rust integration-test harness with an isolated temporary HOME, real SQLite database, and real Harness files. It exercises public services or narrow test hooks across persistence and filesystem boundaries.
- Migration tests use table-driven fixtures for official SQLite schemas v1 through v11 plus legacy JSON. They verify supported data, excluded runtime records, unknown-schema refusal, source-change rollback, idempotent retry, no Harness write, and absence of credential values in reports/errors.
- Credential tests use obvious synthetic sentinel values only. They verify Codex API-key normalization, OAuth non-conversion, needs-credential state, direct app-managed OAuth import without network, and no plaintext staging artifacts.
- Common-config integration tests cover profile lifecycle, stable references, naming rules, format parsing, sensitive-field paths, model exceptions, deep merge, detach materialization, current-provider live rewrite, inactive-provider deferral, and database/filesystem rollback injection.
- Codex switching tests extend the existing provider-command/service precedent to assert atomic `auth.json` plus `config.toml` writes and rollback, and to prove no preserve-official-login behavior was introduced.
- Proxy integration tests extend the existing proxy-command precedent to cover port migration, bind-before-write, distinct ownership markers, foreign-proxy refusal, owned restore, lost-ownership cleanup, and sensitive backup deletion.
- Prompt integration tests use real temporary regular files and platform-supported symbolic links. They verify missing-file creation, whitespace preservation, external edit/delete refresh, disk-wins behavior, link retargeting, broken-link refusal, and preservation of the link itself.
- Model tests cover Fable role mapping/fallback/`[1M]`, Claude Desktop version behavior, new-only Codex defaults, provider-private catalog generation and ownership, mapping order, direct Responses mode, and lack of command-line alias behavior.
- Model-test resolution tests verify blank/global and explicit/provider priority for both single and batch paths while proving runtime/profile/catalog models are ignored. HTTP requests use local mocks and never real provider keys.
- The secondary automated seam is the existing React full-App integration setup with the centralized Tauri invoke mock and state store. It validates first-run decisions, migration states, profile workflows, provider creation defaults, test-target controls, prompt dirty-state behavior, tray settings, compact About content, and removal of marketing displays.
- Focused component or pure-function tests are added only for combinatorial boundaries such as sensitive-key patterns, JSON/TOML composition, deterministic profile naming, and icon/config metadata. They support rather than replace the two integration seams.
- Packaging/static checks verify Lite identity values, version, updater disablement, generated catalog name, WebDAV root, autostart name, deep-link scheme, and that colored icon outputs derive from the approved master.
- Manual desktop smoke acceptance covers side-by-side installation, process/data separation, actual tray left/right click on Windows and macOS, unchanged Linux tray behavior, OS deep-link registration, real watcher delivery, symbolic-link behavior, proxy ownership interaction, installer/tray icons, and macOS template rendering.
- Regression suites for untouched modules remain green. Test review explicitly rejects broad snapshot churn or tests that merely encode current implementation structure.

## Out of Scope

- Rebasing the product on CC Switch 3.16.5 or continuously tracking upstream.
- Bringing back the 3.16.5 preserve-official-login behavior for third-party Codex providers.
- Backporting unrelated 3.16.5 usage, session, sync, tool-management, OAuth, verification-badge, or other feature expansions.
- Rewriting model-test request protocols, adapters, retry algorithms, streaming checks, or success criteria beyond target-model resolution.
- Rewriting existing provider models in migrated providers or explicit built-in presets.
- Turning Codex menu mappings into global aliases or intercepting `codex -m`.
- Adding prompt profiles, prompt switching, Claude Desktop prompts, or prompt deep-link imports.
- Adding common-config profiles to Claude Desktop, OpenCode, OpenClaw, or Hermes.
- Encrypting all upstream-compatible local storage at rest or redesigning the existing database/WebDAV security model. Lite prevents additional plaintext migration artifacts and profile secret leakage but retains compatible final local credential storage.
- Synchronizing official and Lite private databases, OAuth stores, or profile changes after one-time migration.
- Automatically merging multiple official data sources.
- Guessing migration support for official schemas newer than v11.
- Writing Harness actual configuration as a side effect of migration completion or ordinary application startup.
- Supporting concurrent proxy takeover of the same Harness by Lite and another local proxy.
- Creating a Lite website, updater endpoint, signing infrastructure, or release service in this scope.
- Adding Android/iOS releases, new UI languages, a landing page, or a broad visual redesign.
- Removing functional provider presets, API-key links, safety notices, upstream copyright, repository attribution, or the MIT license.
- Changing modules and workflows not required by the user stories in this PRD.

## Further Notes

- The observed 3.16.5 Codex issue is a deliberate credential-projection policy, not a filesystem permission failure: third-party keys may be placed in `experimental_bearer_token` while `auth.json` is preserved. Lite intentionally chooses the 3.15.0 atomic write contract instead.
- Upstream code remains MIT-licensed and attributed. CC Switch Lite is an independent distribution and is not intended as an upstream pull request.
- Claude Desktop Fable routing depends on Claude Desktop 1.12603.1 or later.
- Codex must restart to reload a generated model catalog after mapping changes.
- The official instance and Lite instance remain capable of overwriting the same Harness actual configuration through explicit ordinary actions. This is intentional and communicated as last-writer-wins; only proxy takeover has ownership protection because restoration carries destructive risk.
- The active glossary and ADRs define canonical terms for official instance, Lite instance, protected one-time migration, application coexistence, proxy takeover ownership, global prompt files, common-config profiles, provider base configuration, effective configuration, and profile save transaction.
