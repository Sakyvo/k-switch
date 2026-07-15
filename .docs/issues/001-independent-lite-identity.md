Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 1–15)

## What to build

Produce an installable CC Switch Lite 1.0.0 shell that can coexist with official CC Switch. Apply a Lite-owned identity to packaging, runtime state, private storage, generated support files, and visible branding while deliberately retaining the real shared Harness paths. Disable automatic updates until Lite owns a release endpoint and signing key, and regenerate the approved red-accent icon set from one master asset.

## Acceptance criteria

- [ ] Product metadata consistently identifies `CC Switch Lite` version `1.0.0` with Tauri identifier `com.ccswitch.lite`.
- [ ] Lite uses its own single-instance identity, data directory, database, settings, logs, local-storage keys, deep-link scheme, autostart entry, and Claude Desktop profile.
- [ ] Default runtime namespaces are `15731` for the proxy, `cc-switch-lite-sync` for WebDAV, and `cc-switch-lite-model-catalog.json` for the generated Codex catalog.
- [ ] Official CC Switch and Lite can be installed and launched side by side without sharing private application state.
- [ ] Claude, Codex, Gemini, and other Harness actual configuration paths remain their real shared locations.
- [ ] Automatic update checks and upstream updater endpoints cannot download or install an upstream release under the Lite identity.
- [ ] Colored application and Windows/Linux tray icons preserve the upstream geometry while replacing only the upper-left and lower-left blue regions with red.
- [ ] macOS uses the approved monochrome template status icon and the tooltip identifies `CC Switch Lite`.
- [ ] Windows, macOS, and Linux packaging/static checks verify all Lite identity constants and output metadata.
- [ ] Existing Chinese, English, and Japanese product-name strings use the Lite identity.

## Blocked by

None - can start immediately
