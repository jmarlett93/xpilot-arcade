# Send Player Input from rebindable keys

Status: planned

Before: a joined Player sees the playing screen but cannot steer.
After: held keys and the mouse (with pointer lock) send Player Input on change and at least every 100 ms; the Settings Panel lists every control, rebinds it, swaps clashes, resets to the classic defaults, and remembers bindings.
See it: join, press `ShiftLeft` to thrust; open Settings, bind thrust to `KeyW`, reload, and `KeyW` thrusts.
Files: planned: `src/client/control-binding.ts`, `settings-panel.ts`, input module, unit test, `e2e/player-input.spec.ts`
Checks: planned: `npm run check && npm run e2e`

Area: frontend. Depends on: Show the join and connection screens (PR-13).

## Slice of the end state

Turn held keys and the mouse into Player Input, and let the Player rebind every control in a Settings Panel the browser remembers.

Requirements: `BEHAVIOR-send-player-input` ([technical spec](../technical-spec.md)).

## Glossary rows

Control Binding, Settings Panel.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
keydown/up (KeyboardEvent.code) -> bindings -> controls bitset ; mouse move -> turn
send on change and every 100 ms ; blur -> all released ; ignore while menu/text focused
rebindControl(control, code): if code used -> swap and announce ; saveControlBindings
```
