Status: done

## Parent

.docs/prd/2026-08-17-provider-editor-and-entry-polish.md

## What to build

Focus the add-provider catalogue on the custom entry and the application's official preset, filtering only the add flow without mutating the preset registries. Visible choices become: Claude - Custom + Claude Official; Codex - Custom + OpenAI Official (Azure OpenAI is not offered despite its official flag); Gemini - Custom + Google Official; Hermes - Custom + Nous Research; Claude Desktop, OpenCode, and OpenClaw - Custom only. Universal-provider presets and their management entry are hidden from this flow. Existing preset definitions, universal-provider records, existing providers, migration data, and import paths are untouched.

## Acceptance criteria

- [x] The Claude add flow shows exactly Custom and Claude Official.
- [x] The Codex add flow shows exactly Custom and OpenAI Official; Azure OpenAI is not listed.
- [x] The Gemini add flow shows exactly Custom and Google Official.
- [x] The Hermes add flow shows exactly Custom and Nous Research.
- [x] Claude Desktop, OpenCode, and OpenClaw add flows show Custom only.
- [x] Universal-provider presets and the management entry are not reachable from the add flow.
- [x] Preset registries, existing providers, migrations, and imports are unchanged; filtering lives only in the add page.
- [x] Frontend tests assert the exact allowed preset lists per application and the hidden management entry.
- [x] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

None - can start immediately
