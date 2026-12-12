# Make menus keyboard and screen-reader accessible

Status: planned

Before: name entry, refusals, the Leave menu and the Settings Panel work with a mouse but are not audited for keyboard and screen-reader use.
After: those screens are native labeled controls with visible focus, AA contrast and announced status changes; axe reports zero violations and a keyboard-only run joins, rebinds and leaves.
See it: unplug the mouse: Tab to Join, Enter, Escape opens the menu, Tab to Settings, rebind, Escape, Leave.
Files: planned: markup and style changes under `src/client/`, `e2e/accessibility.spec.ts`
Checks: planned: `npm run e2e`

Area: frontend. Depends on: Send Player Input from rebindable keys (PR-14).

## Slice of the end state

Make everything outside the canvas usable by keyboard and screen reader at WCAG 2.2 AA contrast.

Requirements: `BEHAVIOR-make-menus-accessible` ([technical spec](../technical-spec.md)).

## Glossary rows

None.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
form/label/button/dialog only ; refusals in role=alert ; Escape closes dialogs ; no keyboard trap
axe(page, ['wcag2a','wcag2aa','wcag22aa']) == []
```
