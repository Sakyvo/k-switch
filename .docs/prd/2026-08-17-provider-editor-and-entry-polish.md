# Provider Editor and Entry Polish

## Problem Statement

Provider editing currently has four user-facing failures.

First, opening an existing Claude provider can make the form appear to lose its Base URL. Even when the user changes nothing, the form may be considered dirty and block exit. The persisted route is intact, so the defect is in initialization, projection, or the dirty-state baseline rather than in the stored provider data.

Second, the effective configuration preview is not a useful Harness file view. It flattens provenance leaf paths into a synthetic `path = value` list, has no editor line numbers, and does not show the complete files that will be written. Users need to inspect the canonical native output for each actual Harness file while seeing which source contributed each part.

Third, the add-provider screen exposes a large preset catalogue when the Lite workflow only wants a custom entry and the application's official preset. Existing preset definitions and existing providers must remain available to other flows.

Finally, the application switcher spends scarce header space on product names. The requested signal is the application logo, with enough accessible metadata and visual distinction to keep switching understandable.

## Solution

Make provider forms stable under projection and explicit about the files they will write. A form establishes its dirty baseline only after asynchronous initialization has completed. State derived from persisted configuration, formatting, preset hydration, profile projection, or external disk refresh never counts as a user edit. Existing route values, including Claude Base URL, remain intact when an input is hidden or a category is temporarily unresolved.

Replace the synthetic effective-configuration list with a read-only, multi-file native preview. The backend renders canonical text with the same serializer used by the write transaction, masks sensitive values before returning the preview, and returns file status plus source provenance. The frontend presents fixed file tabs, line numbers, selectable text, horizontal scrolling, and source-aware backgrounds without offering an edit or save action.

Limit the add-provider catalogue to the custom entry and the application's official preset. Filter only the add flow; do not delete preset definitions, universal provider records, existing providers, migration data, or management data.

Reduce the application switcher to fixed-size logo buttons. Preserve active state, Claude Code/Desktop badges, tooltips, accessible names, and keyboard operation.

## User Stories

1. As a provider editor user, I want opening an unchanged provider to leave the form clean, so that leaving it never asks me to discard imaginary edits.
2. As a Claude user, I want an existing Base URL to remain present after the form loads, so that opening a provider cannot silently remove a route value.
3. As a provider editor user, I want initialization, formatting, profile projection, and external refreshes excluded from dirty tracking, so that the exit warning represents only my actions.
4. As a provider editor user, I want an external Harness change to replace the open draft and reset its baseline with a notice, so that disk truth remains authoritative.
5. As a user, I want the effective configuration labelled with the project's canonical term, so that the UI matches the domain glossary.
6. As a Claude user, I want to see the complete canonical `settings.json` file, so that I can inspect exactly what Claude Code will read.
7. As a Codex user, I want `config.toml` and `auth.json` shown as separate files, so that configuration and credentials are not collapsed into one misleading view.
8. As a Gemini user, I want `.env` and `settings.json` shown as separate files, so that routing environment and common settings are both visible.
9. As a user, I want the effective preview to use the same canonical serializer as the write transaction, so that what I inspect cannot differ from what Lite writes.
10. As a user, I want absent files that will remain absent identified explicitly, so that an empty editor cannot be mistaken for a file that will be created.
11. As a user, I want sensitive values masked while keys and structure remain visible, so that I can understand the configuration without exposing credentials.
12. As a user, I want the effective preview to use the existing editor presentation with line numbers, so that long native files remain scannable.
13. As a user, I want to select and copy preview text but not edit it, so that the effective result stays read-only while remaining useful.
14. As a user, I want routing, common configuration, and local-route overlay lines visibly distinguished, so that I can understand the composition at a glance.
15. As a user, I want mixed-source structures, comments, blank lines, and line numbers to remain neutral, so that colour never falsely claims a single owner.
16. As a user, I want file tabs in a stable application-specific order, so that the same file is always the first place I look.
17. As a new Claude user, I want only Custom and Claude Official presets, so that the add flow is focused.
18. As a new Codex user, I want only Custom and OpenAI Official presets, so that unrelated gateways do not crowd out the official route.
19. As a new Gemini user, I want only Custom and Google Official presets, so that the add flow matches the application.
20. As a new Hermes user, I want only Custom and Nous Research, so that its official route remains available without the wider catalogue.
21. As a new Claude Desktop, OpenCode, or OpenClaw user, I want only Custom, so that the UI does not imply an official preset that does not exist.
22. As an existing user, I want filtering limited to the add page, so that existing providers, migrations, and preset definitions are untouched.
23. As a user, I want the application switcher to show only logos, so that the header is compact and consistent.
24. As a keyboard or screen-reader user, I want each logo button to retain an accessible application name and tooltip, so that removing visible text does not remove meaning.
25. As a Claude user, I want the Code/Desktop badge to remain visible, so that the two Claude targets cannot be confused.

## Implementation Decisions

**Dirty-state baseline.** The provider form owns one canonical initial snapshot after all asynchronous provider, preset, profile, and structured-config state has settled. Derived field state is hydrated from that snapshot without invoking change handlers. Only explicit user input, preset selection, profile selection, or other user actions advance the dirty state. External disk replacement installs a new snapshot and clears dirty state according to the existing disk-truth contract.

**Base URL preservation.** Claude route extraction must distinguish “not yet hydrated” from “empty.” A hidden Base URL control must not remove or normalize the persisted route. Clearing the route is a deliberate user action and remains visible in the dirty comparison.

**Effective-file contract.** Composition remains backend-owned. The backend returns the canonical rendered files that the current save or switch would write, their stable labels and order, an explicit missing/unchanged status where applicable, and provenance sufficient to colour rendered content. The contract covers the actual Harness file set: Claude `settings.json`; Codex `config.toml` and `auth.json`; Gemini `.env` and `settings.json`.

**Canonical serialization.** The preview uses the same native serializer and normalization rules as the atomic write path. It is not a byte-preserving mirror of an earlier file and does not promise to retain comments or incidental formatting. The preview is still the complete effective file result, not a path/value summary.

**Redaction boundary.** Sensitive values are masked before the preview crosses the backend/frontend boundary. Credential field names, object structure, and non-secret routing metadata such as Base URL and model identifiers remain visible. No raw API key, token, account value, or secret-like scalar is emitted to UI state, logs, error details, or new plaintext files.

**Provenance rendering.** Value lines receive the source colour for their owning leaf. A structural line inherits a source colour only when every descendant belongs to that source. Mixed structures, comments, blank lines, headers, and the line-number gutter use a neutral background. The three source categories remain provider routing, common configuration, and local-route transient overlay.

**Preview interaction.** The existing editor-style component is reused or extended for read-only rendering. Each file has line numbers, selectable text, horizontal scrolling, and no editable cursor or effective-config save action. Tabs are fixed and main-file-first: Claude `settings.json`; Codex `config.toml` then `auth.json`; Gemini `.env` then `settings.json`.

**Add-provider filtering.** The add flow derives a small visible list without mutating the preset registries. The allowed official mapping is Claude Official, OpenAI Official, Google Official, and Nous Research respectively. Claude Desktop, OpenCode, and OpenClaw expose only Custom. Universal-provider management is not offered from this focused add flow.

**Application switcher.** Visible app buttons keep fixed dimensions, active styling, keyboard semantics, accessible labels, tooltips, and existing Claude Code/Desktop badges. Product names are removed from visible button content for every supported application.

**Localization.** New and changed visible strings, including Effective Configuration, file status, source labels, masking state, and accessible names, ship in Chinese, English, and Japanese.

## Testing Decisions

Tests assert externally observable behavior and use placeholder credentials only. They do not assert private helper shapes, call order, serializer internals, or an implementation-specific state variable.

**Backend seam.** Extend the existing provider/configuration library integration seam to cover: clean initialization with a populated Claude Base URL; canonical multi-file rendering; file ordering and missing-file status; redaction of credential values; provenance for value, structural, and mixed lines; and preservation of route values when controls are hidden. Codex's atomic `auth.json` plus `config.toml` behavior remains covered by its existing rollback tests.

**Frontend seam.** Extend the shared mock-backend component tests with the real provider form, effective preview, add-provider flow, and application switcher. Assert no dirty warning after projection-only updates, reset on external replacement, read-only selection/copy behavior, line numbers and source backgrounds, fixed file tabs, exact allowed preset lists, hidden universal management, logo-only buttons, badges, tooltips, and accessible names.

**Localization seam.** Check that all new keys resolve in Chinese, English, and Japanese and that no visible fallback exposes the old “Merged Config” wording.

**Security coverage.** Assert that preview payloads and rendered UI contain mask markers rather than fixture secrets, while retaining field paths and non-secret metadata. Assert that missing-file messaging does not fabricate content.

## Out of Scope

- Byte-preserving retention of TOML comments, original ordering, or incidental whitespace.
- Editing or saving from the effective preview.
- Deleting, renaming, or reclassifying preset definitions in the source registries.
- Removing or migrating existing providers, universal-provider data, or user-created configuration profiles.
- Changes to the routing boundary, proxy ownership rules, Codex atomic-write protocol, or Harness file formats.
- Adding official presets for Claude Desktop, OpenCode, or OpenClaw.
- Adding support for new applications or new configuration files beyond the agreed file sets.
- Broader visual redesign of provider forms or the application header.

## Further Notes

The existing layered-configuration ADR records the canonical serializer, multi-file preview, redaction, fixed file order, and provenance background rules. The glossary uses “有效配置” for the complete projected file set and “敏感值遮蔽” for the presentation boundary. This PRD is intended to be split into vertical issues so the dirty-state repair, effective-file preview, add-flow filtering, and logo-only switcher can each be demonstrated independently.
