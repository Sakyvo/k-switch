Status: done

## Parent

.docs/prd/2026-08-17-provider-editor-and-entry-polish.md

## What to build

Replace the synthetic `path = value` effective-configuration list with a read-only native file preview for Claude, establishing the end-to-end contract the other Harnesses will reuse. The backend renders the complete canonical `settings.json` with the same serializer and normalization rules as the atomic write path, masks sensitive values before the preview crosses the backend/frontend boundary, and returns file status plus provenance sufficient for line-level colouring. The frontend presents the result in the existing editor-style component: line numbers, selectable and copyable text, horizontal scrolling, source-aware backgrounds, and the canonical "有效配置 / Effective Configuration" label in all three locales. No editing cursor and no effective-config save action. A file that is absent and will not be created is labelled explicitly instead of being shown as empty.

## Acceptance criteria

- [x] The preview shows the complete canonical `settings.json` that the current save or switch would write, not a flattened path/value summary.
- [x] Preview text comes from the same serializer as the write transaction, so inspection cannot differ from what Lite writes.
- [x] Credential values are masked while field names, structure, Base URL, and model identifiers remain visible; no fixture secret appears in payloads or rendered UI.
- [x] Value lines carry their owning source's colour; a structural line is coloured only when every descendant shares that source.
- [x] Mixed-source structures, comments, blank lines, headers, and the line-number gutter use a neutral background; the three source categories remain provider routing, common configuration, and local-route transient overlay.
- [x] The view keeps line numbers, selection, copy, and horizontal scrolling, and offers no edit or save capability.
- [x] A file that does not exist and will not be created says so explicitly rather than rendering as an empty file.
- [x] The UI uses "有效配置 / Effective Configuration" and no visible surface falls back to the old "Merged Config" wording.
- [x] Backend tests cover canonical rendering, redaction, missing-file status, and provenance for value, structural, and mixed lines.
- [x] Frontend tests cover read-only selection/copy, line numbers, source backgrounds, and the new terminology.
- [x] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

- 033-provider-form-hydration-and-base-url.md
