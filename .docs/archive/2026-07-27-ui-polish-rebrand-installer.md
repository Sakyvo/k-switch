# UI-polish + rebrand + installer handoff

## Current goal

Applied five user-requested UI/identity changes to CC Switch Lite and produced a fresh NSIS installer carrying them.

## Verified state

All five changes are implemented and green; an installer was built from them.

1. **New logo** — Replaced the entire `src-tauri/icons/` set (icon.png/icns/ico, Windows Square logos, StoreLogo, Android mipmap all densities, iOS AppIcon all sizes) plus `assets/branding/cc-switch-lite-master.png` from the user-supplied `未标题-2.png` (red/orange/amber starburst). macOS tray template icons left untouched per ADR-0001. `src-tauri/tests/lite_identity.rs` icon test renamed to `lite_master_icon_matches_approved_brand_asset` with anchor pixels updated to orange `[240,134,68]` / amber `[252,178,38]`; red-region anchors still assert red-dominant. ADR-0001, issue 001, PRD updated to drop the old "upper-left/lower-left blue→red" language in favor of "approved Lite brand starburst icon".
2. **Common-config profile save → auto-return** — `CommonConfigProfiles.tsx` `saveManagedProfile` calls `setIsManagerOpen(false)` after a successful save; the sonner toast renders outside the panel portal so it survives the close. Failed saves still keep the dirty draft. Test asserts `profile-manager` disappears after a successful save.
3. **Five quick toggles default-on for new Claude providers** — `CLAUDE_DEFAULT_CONFIG` in `opencodeFormUtils.ts` now ships `attribution.commit/pr=""`, `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`, `ENABLE_TOOL_SEARCH=true`, `CLAUDE_CODE_EFFORT_LEVEL=max`, `DISABLE_AUTOUPDATER=1`. `CommonConfigEditor` toggles are derived from the config JSON, so unchecking removes the key from that provider only — per-provider independent. Edit mode uses `initialData`, unaffected.
4. **Lite-added dropdowns → original rounded Radix Select** — `CommonConfigProfiles.tsx` profile selector and `NewProviderCommonConfigSettings.tsx` three new-provider selectors converted from native `<select>` to `@/components/ui/select` (same component as the upstream API-format dropdown). `RectifierConfigPanel` and `OfficialMigrationDialog` `<select>`s are upstream-3.15.0 baseline (git-untouched) and were deliberately NOT changed per the "selective backport only" rule. Codex "global default model" is `<Input>`+`<datalist>`, not a dropdown, also untouched.
5. **Codex menu mapping empty-row blur auto-delete** — `CodexFormFields.tsx` adds `commitMappingBlur(index)`: on blur, if both `displayName` and `model` are empty, the row is removed from `modelMappings`. Both `<Input>`s bind `onBlur={() => commitMappingBlur(index)}`. Backend `normalizeCodexMenuMappings` already filters empty mappings; the frontend delete prevents the user saving with visible empty rows. New test `removes a mapping row when both inputs are empty on blur` passes.

### Verification results

- `tsc --noEmit` → exit 0
- `vitest` full suite → 65 files / 330 tests pass (select tests now mock `@/components/ui/select` because Radix Select needs PointerCapture polyfill in jsdom and `SelectTrigger` is a button that can't read `.value`)
- `prettier --check` on edited files → clean
- `cargo fmt --check` → clean
- `cargo clippy --test lite_identity -- -D warnings` → no warnings
- `cargo test --test lite_identity` → 6/6 pass (incl. updated icon test)

### Installer built

- `vite build` → `.target/web/` (15.77s)
- `tauri build --bundles nsis --ci -c '{"build":{"beforeBuildCommand":""}}'` (empty beforeBuildCommand because pnpm isn't on this machine's PATH; frontend pre-built) → release compile 16m23s + NSIS pack
- Installer: `.target/cargo/release/bundle/nsis/CC Switch Lite_1.0.0_x64-setup.exe` (9,782,698 bytes)
- SHA-256: `057c47a7f0c7a4a138ee3408db9f1d3396ae875d6160fe39cd1c8682c642c614`
- Exe: `.target/cargo/release/cc-switch-lite.exe`
- Non-blocking bundler warning about missing `__TAURI_BUNDLE_TYPE` is expected (updater disabled in Lite config).

## Next entry point

Run `pickup`. The work is complete and committed-able; the only remaining step is deciding whether to commit the changes (currently all uncommitted in the working tree, mixed with the pre-existing Lite baseline work). No follow-up implementation is pending.

## Open questions

- Whether to commit the icon/UI changes (and the broader uncommitted Lite work they sit on) now, or hold for a batch commit. User has not authorized a commit.
- Manual GUI installer acceptance (two NSIS finish-page scenarios from the prior handoff) still not run this session — only relevant if treating this build as a release candidate.
- The `__TAURI_BUNDLE_TYPE` bundler warning: leave as-is (updater is intentionally disabled) or investigate separately. Out of scope for this request.

## Files touched this session (non-exhaustive, excluding icon binaries)

- `src/components/providers/forms/CommonConfigProfiles.tsx`
- `src/components/settings/NewProviderCommonConfigSettings.tsx`
- `src/components/providers/forms/CodexFormFields.tsx`
- `src/components/providers/forms/helpers/opencodeFormUtils.ts`
- `src-tauri/tests/lite_identity.rs`
- `.docs/adr/0001-separate-app-shared-harness.md`, `.docs/issues/001-independent-lite-identity.md`, `.docs/prd/2026-07-15-cc-switch-lite.md`
- `tests/components/ClaudeCommonConfigProfiles.test.tsx`, `tests/components/NewProviderCommonConfigSettings.test.tsx`, `tests/components/ProviderFormCodexMappings.test.tsx`
- All files under `src-tauri/icons/` and `assets/branding/cc-switch-lite-master.png`

## Suggested skills

- `pickup` to resume from this handoff.
- `codex-review` if a focused review of the UI changes is wanted before commit.
- `agents-md-init` (wrap-up) only if the user wants to close out the issue batch — the 15 issues are all `done` but the batch hasn't been archived.
