# Render the Match view

Status: planned

## Changed since v1

- Added: depends on Spawn and apply Items (PR-12), so drawn Items exist; no acceptance check sees an Item drawn (Depends on, Slice)

Before: the playing screen is an empty canvas.
After: the canvas draws Snapshots about 100 ms behind, centered on the Player's Ship; the Scoreboard lists Players and Robots; a polite live region reads "Score 31 · Fuel 72% · Shield off"; explosions never flash the screen; names are text only.
See it: join `ndh`, fly, get destroyed by a Robot, and read "Destroyed — respawning in 3 s" beside the canvas.
Files: planned: `src/client/match-view.ts`, `scoreboard-view.ts`, text-state module, `e2e/match-view.spec.ts`
Checks: planned: `npm run e2e`

Area: frontend. Depends on: Show the join and connection screens (PR-13), Resolve Dogfight Kills and Respawns (PR-10), Spawn and apply Items (PR-12).

## Slice of the end state

Draw the Map, Ships, shots, Items and the Scoreboard on a Canvas centered on the Player's Ship, with essential state as text and no flashing.

Requirements: `BEHAVIOR-render-match-view` ([technical spec](../technical-spec.md)). Item drawing has no acceptance check in the approved spec.

## Glossary rows

Scoreboard (split).

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
frame: s = interpolate(buffer, now - 100ms) ; camera = self ship
  draw walls, decor, items, ships, shots, explosions (local, never full-canvas)
  textState (<= 2/s, aria-live polite) ; gap > 500 ms -> 'Connection unstable'
renderScoreboard(entries): rows via textContent
```
