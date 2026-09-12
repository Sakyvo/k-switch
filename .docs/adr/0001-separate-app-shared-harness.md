# Separate App Identity, Shared Harness Configuration

CC Switch Lite uses an application identity and data store independent from upstream CC Switch so both applications can be installed and run side by side. Its product name is `CC Switch Lite`, Tauri identifier is `com.ccswitch.lite`, data directory is `~/.cc-switch-lite`, database is `cc-switch-lite.db`, deep-link scheme is `ccswitch-lite://`, default proxy port is `15731`, default WebDAV root is `cc-switch-lite-sync`, and generated Codex catalog is `cc-switch-lite-model-catalog.json`. Autostart, tray, logs, local storage, and the Claude Desktop profile also use Lite-specific identities. Automatic updates remain disabled until Lite has its own release source, while upstream attribution and license links remain available.

Lite ships an approved standalone brand icon (a starburst with red, orange, and amber arcs on a transparent background) regenerated to every platform size from one master asset at `assets/branding/cc-switch-lite-master.png`. The application UI otherwise retains the 3.15.0 visual design.

The macOS status-bar asset remains a monochrome template silhouette because macOS discards source colors for template icons; its Lite identity is conveyed by the tray tooltip. Colored application assets and Windows/Linux tray assets use the approved Lite brand icon.

An official-to-Lite migration retains WebDAV connection details, profile, and enablement settings, but never uses the official remote namespace and never starts synchronization before the migration transaction succeeds. This prevents a migrated Lite database from replacing the official instance's cloud snapshot.

Proxy routes, failover policy, retry, timeout, and pricing configuration migrate, but the running server and per-harness takeover flags do not. The upstream default port `15721` maps to Lite's `15731`; explicit custom ports remain unchanged. Lite therefore starts without proxy takeover after migration, and a later manual start must fail before changing live harness files if its selected port is unavailable.

Both applications deliberately manage the same live harness configuration because isolating those files would prevent Lite from switching the Claude Code, Codex, and other harnesses the user actually runs; concurrent writes therefore use last-writer-wins semantics.

Proxy takeover is the exception because it carries a restore backup. Lite uses an instance-specific marker and refuses to take over a harness that already points to another local proxy. It restores a backup only while the live configuration still points to Lite's own proxy address and marker; after ownership is lost, it clears only its own takeover state and sensitive backup. Ordinary provider switches remain last-writer-wins.

Disk-derived configuration treats Lite-owned proxy endpoints, credential placeholders, and ownership markers as transient takeover overlays rather than user configuration. While ownership remains valid, external changes to non-routing fields can still be discovered; losing the marker ends ownership and forbids Lite from restoring its backup over the external configuration.
