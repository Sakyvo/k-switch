Status: done

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Flip the tray left-click action default so a fresh installation opens and focuses the main window. The configurable device preference itself already exists and is retained; only the default value and its documentation change.

## Acceptance criteria

- [ ] Out of the box, left-clicking the tray icon opens and focuses the main window.
- [ ] Right-click always shows the shortcut menu, unaffected by the preference.
- [ ] The preference remains available so a user can restore the shortcut menu on left-click.
- [ ] A value a user previously saved explicitly is honoured and is not rewritten by the default change.
- [ ] Showing an already-visible main window focuses it rather than hiding it.
- [ ] Linux continues to hide the unsupported setting and retains existing tray behaviour.
- [ ] Backend tests cover the new default, explicit-value preservation, and platform support.
- [ ] Frontend tests cover the control's default state.
- [ ] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

None - can start immediately
