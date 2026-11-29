# Send Player Input from rebindable keys and show the Source Link

Status: planned

## Changed since v1

- Added: the Source Link on name entry and in the Settings Panel, its glossary row and check, from the removed Show the Source Link (PR-17) (all sections)
- Changed: display name is now "Send Player Input from rebindable keys and show the Source Link" (title)

Before: a joined Player sees the playing screen but cannot steer, and the client does not say where its source is.
After: held keys and the mouse (with pointer lock) send Player Input on change and at least every 100 ms; the Settings Panel lists every control, rebinds it, swaps clashes, resets to the classic defaults, and remembers bindings; name entry and Settings show "Source (GPL-2.0-or-later)" (to `<repo>/tree/v<version>` in a release build) and "License".
See it: join, press `ShiftLeft` to thrust; open Settings, bind thrust to `KeyW`, reload, and `KeyW` thrusts; both screens show the Source and License links.
Files: planned: `src/client/control-binding.ts`, `settings-panel.ts`, input module, `source-link.ts`, unit test, `e2e/player-input.spec.ts`, `e2e/source-link.spec.ts`
Checks: planned: `npm run check && npm run e2e`

Area: frontend. Depends on: Show the join and connection screens (PR-13).

## Slice of the end state

Turn held keys and the mouse into Player Input, let the Player rebind every control in a Settings Panel the browser remembers, and link the client to the exact source and license of its build.

Requirements: `BEHAVIOR-send-player-input`, `BEHAVIOR-show-source-link` ([technical spec](../technical-spec.md)).

## Glossary rows

Control Binding, Settings Panel, Source Link.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
keydown/up (KeyboardEvent.code) -> bindings -> controls bitset ; mouse move -> turn
send on change and every 100 ms ; blur -> all released ; ignore while menu/text focused
rebindControl(control, code): if code used -> swap and announce ; saveControlBindings
renderSourceLink(info: SourceInfo): release ? `${repo}/tree/v${version}` : repo + ' (development build)' ; + 'License'
```
