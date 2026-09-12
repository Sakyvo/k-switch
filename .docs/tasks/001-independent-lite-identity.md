Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 1–15)

## What to build

Produce an installable CC Switch Lite 1.0.0 shell that can coexist with official CC Switch. Apply a Lite-owned identity to packaging, runtime state, private storage, generated support files, and visible branding while deliberately retaining the real shared Harness paths. Disable automatic updates until Lite owns a release endpoint and signing key, and regenerate the approved Lite brand icon set from one master asset.

## Acceptance criteria

- [x] Product metadata consistently identifies `CC Switch Lite` version `1.0.0` with Tauri identifier `com.ccswitch.lite`.
- [x] Lite uses its own single-instance identity, data directory, database, settings, logs, local-storage keys, deep-link scheme, autostart entry, and Claude Desktop profile.
- [x] Default runtime namespaces are `15731` for the proxy, `cc-switch-lite-sync` for WebDAV, and `cc-switch-lite-model-catalog.json` for the generated Codex catalog.
- [x] Official CC Switch and Lite can be installed and launched side by side without sharing private application state.
- [x] Claude, Codex, Gemini, and other Harness actual configuration paths remain their real shared locations.
- [x] Automatic update checks and upstream updater endpoints cannot download or install an upstream release under the Lite identity.
- [x] Colored application and Windows/Linux tray icons use the approved Lite brand icon (red/orange/amber starburst), regenerated to every platform size from one master asset.
- [x] macOS uses the approved monochrome template status icon and the tooltip identifies `CC Switch Lite`.
- [x] Windows, macOS, and Linux packaging/static checks verify all Lite identity constants and output metadata.
- [x] Existing Chinese, English, and Japanese product-name strings use the Lite identity.

## Blocked by

None - can start immediately

## Verification

- `lite_identity` runs six isolated tests for Lite-owned runtime namespaces, private data/database paths, shared Harness paths, default proxy port, deep-link isolation, and the approved Lite brand icon.
- Frontend identity tests cover product/version metadata, renderer storage keys, native integration names, updater removal, package metadata, window title, and all three locales.
- Packaging files, Flatpak metadata, Tauri configuration, Info.plist, autostart, tray, WebDAV, and generated catalog constants use the centralized Lite identity; full TypeScript, production-build, Rust, and static checks pass.
- Release smoke should install and launch Lite beside official CC Switch on Windows, macOS, and Linux, then verify distinct process/data/tray/deep-link identities and the monochrome macOS template icon.
