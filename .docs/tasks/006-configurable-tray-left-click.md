Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 70–75)

## What to build

Add a device-local tray preference that changes only left-click behavior. Keep the shortcut menu as the default and as the permanent right-click action, while allowing Windows and macOS users to make left-click show and focus the main window immediately.

## Acceptance criteria

- [x] A device setting named for the tray left-click action defaults to showing the shortcut menu.
- [x] With the setting enabled, both left-click and right-click display the shortcut menu.
- [x] With the setting disabled, left-click shows and focuses the main window without toggling a visible window to hidden.
- [x] Right-click always displays the shortcut menu regardless of the setting.
- [x] Windows and macOS apply a setting change at runtime without application restart.
- [x] Linux hides the unsupported setting and retains existing tray behavior.
- [x] The setting migrates only as a device preference where appropriate and does not alter provider data.
- [x] Frontend tests cover control state and persistence; platform smoke tests cover real left/right click and focus behavior.

## Blocked by

- `001-independent-lite-identity.md`

## Verification

- Rust tests cover the legacy/default setting, supported-platform preference, left-button release action, and non-left/menu-mode no-op paths.
- React tests cover the visible enabled control, auto-save payload, and Linux-hidden state.
- Release smoke on Windows and macOS: verify default left/right menu display; disable the setting and verify left-click opens/focuses both hidden and already-visible main windows while right-click still opens the menu; re-enable it without restarting and verify left-click returns to the menu.
- Release smoke on Linux: verify the setting is absent and the existing tray menu behavior is unchanged.
