Status: done

## Parent

.docs/prd/2026-08-17-provider-editor-and-entry-polish.md

## What to build

Reduce the application switcher to fixed-size logo-only buttons for every supported application, removing visible product names while preserving everything that carries meaning: active state styling, Claude Code/Desktop distinction badges, tooltips, accessible names (`aria-label`), and keyboard operation.

## Acceptance criteria

- [x] No application switcher button renders a visible product name.
- [x] Buttons keep fixed dimensions and existing active-state styling.
- [x] Claude Code and Claude Desktop keep their distinction badges.
- [x] Each button retains a tooltip and an accessible application name for screen readers.
- [x] Keyboard focus and activation behave exactly as before.
- [x] Frontend tests cover logo-only rendering, badges, tooltips, accessible names, and fixed sizing.
- [x] User-visible strings ship in Chinese, English, and Japanese.

## Blocked by

None - can start immediately
