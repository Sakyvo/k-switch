# ADR 0007: Rename the Product to K Switch

## Status

Accepted (2026-09-07)

## Context

The product shipped no public release under the name CC Switch Lite and carries upstream's brand inside its own name, which invites confusion with the official instance the product deliberately coexists with (ADR 0001). A rename was requested. A partial rename (display name only) would leave two naming systems coexisting across the data directory, deep-link scheme, WebDAV namespace, tray id, and logs forever. Because the product is unpublished, there is no installed-base compatibility burden: the rename window is now or never.

## Decision

Rename completely to **K Switch** across every user-visible and system-level identifier: product name, executable/bundle names, Tauri identifier `com.kswitch.app`, data directory `.k-switch`, database filename `k-switch.db`, deep-link scheme `k-switch`, WebDAV default namespace `k-switch-sync`, Codex model-catalog filename `k-switch-model-catalog.json`, tray id, log stem, and theme storage key. Version numbering restarts at 1.0.0 under the K Switch identity; the upstream 3.15.0 baseline policy of ADR 0002 is unchanged.

Two deliberate exceptions are kept as-is: the local proxy default port 15731 and the Claude Desktop profile UUID. Neither is an identity conflict; changing them would only break existing scripts and profile bindings.

For the single existing local instance, a one-shot relocation renames an old data directory in place when the new one is absent; when both exist the user chooses. No field-level migration is performed and stored WebDAV remote paths are not rewritten — the old remote namespace is the user's to dispose of.

## Consequences

- `CONTEXT.md` terminology was renamed wholesale (Lite 实例 → K Switch 实例, etc.); historical documents keep the old name as history.
- ADR 0001's separation stance is unchanged in substance; only the Lite identifiers it references are renamed.
- No automatic-update channel inherits the rename; publishing a K Switch release endpoint remains future work.
