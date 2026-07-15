Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 70–75)

## What to build

Add a device-local tray preference that changes only left-click behavior. Keep the shortcut menu as the default and as the permanent right-click action, while allowing Windows and macOS users to make left-click show and focus the main window immediately.

## Acceptance criteria

- [ ] A device setting named for the tray left-click action defaults to showing the shortcut menu.
- [ ] With the setting enabled, both left-click and right-click display the shortcut menu.
- [ ] With the setting disabled, left-click shows and focuses the main window without toggling a visible window to hidden.
- [ ] Right-click always displays the shortcut menu regardless of the setting.
- [ ] Windows and macOS apply a setting change at runtime without application restart.
- [ ] Linux hides the unsupported setting and retains existing tray behavior.
- [ ] The setting migrates only as a device preference where appropriate and does not alter provider data.
- [ ] Frontend tests cover control state and persistence; platform smoke tests cover real left/right click and focus behavior.

## Blocked by

- `001-independent-lite-identity.md`
