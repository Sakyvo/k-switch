# ADR 0011: Data Directory Follows the Program (Portable by Default)

## Status

Accepted (2026-09-25)

## Context

K Switch stored its own data under the user's home directory (`~/.k-switch/`), the same shape upstream uses, with an inert `portable.ini` probe in `commands/misc.rs` that only reported a boolean to the About page and changed no path. A "portable edition" therefore did not exist in substance: copying the program folder to another machine lost nothing of its own data but carried none of it either, and the user's request — all data beside the program, not on C: — could not be met by the probe as written.

The physical premise that makes "one build, two shapes" viable: Tauri's NSIS template defaults to `currentUser` install mode, so the installed program lands in `%LOCALAPPDATA%\K Switch\` (writable). On macOS the program lives inside `X.app/Contents/MacOS/`, so "beside the program" must mean *beside the .app bundle*; writing inside the bundle invalidates code signing.

## Decision

The K Switch data directory follows the program. Concretely:

- Windows/Linux: `<program-dir>/data/`. macOS: a sibling of `X.app`.
- If that location is not writable (a `.app` bundle, `Program Files` without admin rights, a read-only mount), fall back to `~/.k-switch/` and state the effective path and reason in the About page.
- There is no portable switch and no mode distinction: the installer and the copied folder behave identically, the installer differing only by creating a shortcut.
- The manual "config directory override" setting is removed — where the program is, the data is. To guard the common misuse of dropping the executable on the Desktop, the launcher warns once (single "OK" action) when the program directory is Desktop/Downloads/Documents/home; the location is not changed and the warning is not repeated for the same path.
- On first run, an existing `~/.k-switch/` is copied into the new location silently (no prompt; the product is unpublished and there is no installed base to protect). A timestamped zip of the old directory is written beside it as a backup; the old directory is left in place and never deleted.
- Harness configuration (Claude/Codex config files, `~/.pi/agent/`, MCP, prompt files) never moves — it is shared truth owned by the harnesses (ADR 0001, ADR 0004, ADR 0008). The official-instance migration (`~/.cc-switch` → K Switch database) is unchanged and independent of this relocation.
- The `portable.ini` probe and the "portable mode" label are deleted; the About page instead shows the effective data directory with a "open containing folder" action.

## Considered Options

- **`portable.ini`-gated portability** (data follows the program only when the marker exists): rejected — it retains two shapes, needs documentation to explain which one you are running, and keeps a mode concept the user explicitly asked to collapse.
- **Always `~/.k-switch`, portable only via a marker**: rejected — this is the status quo; it does not satisfy "not on C:".
- **Error out on a non-writable location**: rejected — macOS bundles and locked-down installs would fail to start; a documented fallback keeps the app usable.
- **Prompt the user to choose copy/start-fresh/leave on first run**: rejected as unnecessary ceremony — unpublished product, no installed base, silent copy with a zip backup is both safer and faster. The explicit "migrate from official CC Switch" flow is a different concern (Claude/Codex database configuration) and is retained unchanged.
- **Keep the config-directory override setting**: rejected — an explicit "wherever the program is, there the data is" rule does not admit a second manual answer; the one real hazard (executable on the Desktop) is handled by a one-time warning instead of a hidden path change.

## Consequences

- `CONTEXT.md` gains the term *K Switch 数据目录*; the old `portable.ini` display surface disappears from the About page.
- Data location now varies by program location, so support and documentation must state how to find the effective path (About page) rather than assuming `~/.k-switch`.
- Relocation on first run is one-way and non-destructive: the old directory remains as a fallback and a timestamped zip is left as a backup.
- Because the program directory is user-chosen, the data directory is user-chosen transitively; there is no hidden state change at runtime.
