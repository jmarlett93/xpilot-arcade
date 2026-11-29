# Spike Ship flight on the ndh Map

Status: planned

Before: no simulation code exists, and facts F-1, F-5, F-10 and F-11 are unknown or assumed.
After: a headless `node:test` parses `maps/ndh.xp2`, flies one Ship under gravity into a wall and fires a shot; the PR note records F-1, F-5, F-10, F-11 and the PT-019 choice.
See it: `node --test spikes/ship-flight-on-ndh/` prints the Ship's path, the wall contact and the shot hit; the PR note lists the four facts.
Files: planned: `spikes/ship-flight-on-ndh/flight.test.ts` and its helper, this PR note
Checks: planned: `npm run check` (spike test included)

Area: backend. Depends on: Create the project skeleton with checks and bundled Maps (PR-01).

## Slice of the end state

Read the facts the simulation rests on (score formula, playable constants, robot port, Maps with no refuel) before the simulation PRs build on them.

Requirements: none; this PR reads facts F-1, F-5, F-10 and F-11 ([technical spec, Facts to verify](../technical-spec.md#facts-to-verify-before-build)).

## Glossary rows

None; the spike exports nothing from `src/`.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
map   = minimalParse('maps/ndh.xp2')       // walls, bases, gravity only
ship  = at(map.bases[0]); thrust 30 ticks; coast 120 ticks
assert ship moved with gravity; assert wall contact
shot  = fire(ship) toward a parked Ship; assert hit
record F-1, F-5, F-10, F-11 in this note
```

## Facts read

Filled in by the build: F-1, F-5, F-10, F-11 with upstream path and line, and the PT-019 choice.
