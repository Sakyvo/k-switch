Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 9, 35–38, and 150–154)

## What to build

Give Lite explicit per-Harness ownership of proxy takeover and recovery. Prevent it from mistaking another local proxy's placeholders for its own, refuse unsafe takeover, restore only owned live state, and preserve an active Lite route when an explicit provider or profile edit updates the underlying restore state.

## Acceptance criteria

- [ ] Lite takeover writes a Lite-specific ownership marker and its configured Lite proxy address for each supported Harness.
- [ ] Detection distinguishes Lite-owned takeover from official CC Switch, another local proxy, and ordinary non-proxy configuration.
- [ ] Enabling takeover is refused before backup or credential sync when another local proxy already owns that Harness.
- [ ] Proxy bind failure occurs before any Harness actual configuration changes.
- [ ] Disable and crash recovery restore a backup only while the live files still contain Lite's own address and marker.
- [ ] If ownership has been lost, Lite clears only its takeover flags and sensitive backup and does not write the current Harness files.
- [ ] A provider switch or common-config profile save during Lite-owned takeover keeps the live route active and updates the correct provider/restore state.
- [ ] Rightful owned restore still recovers the latest explicit provider/profile state rather than an obsolete snapshot.
- [ ] Proxy settings continue to default to port 15731 without changing an explicit custom port.
- [ ] UI status and errors explain foreign ownership and required user action without displaying backup contents or credentials.
- [ ] Integration tests cover official port 15721, Lite port 15731, custom ports, foreign refusal, owned restore, lost ownership, crash recovery, edit-during-takeover, and sensitive-backup deletion.

## Blocked by

- `001-independent-lite-identity.md`
- `003-codex-atomic-third-party-switching.md`
