# Spike Ship flight on the ndh Map

Status: planned

## Changed since v1

- Changed: depends on Load the bundled Classic Maps (PR-03) and loads `ndh.xp2` with `loadClassicMap`; no spike parser (Depends on, Nominal flow)
- Changed: the human decides PT-019 at this PR's approval; F-5 is "yes" if and only if the spike test passes with the ported constants (Facts read)

Before: no simulation code exists, and facts F-1, F-5, F-10 and F-11 are unknown or assumed.
After: a headless `node:test` loads `maps/ndh.xp2` with `loadClassicMap`, flies one Ship under gravity into a wall and fires a shot; the PR note records F-1, F-5, F-10, F-11 and the PT-019 choice.
See it: `node --test spikes/ship-flight-on-ndh/` prints the Ship's path, the wall contact and the shot hit; the PR note lists the four facts.
Files: planned: `spikes/ship-flight-on-ndh/flight.test.ts` and its helper, this PR note
Checks: planned: `npm run check` (spike test included)

Area: backend. Depends on: Create the project skeleton with checks and bundled Maps (PR-01), Load the bundled Classic Maps (PR-03).

## Slice of the end state

Read the facts the simulation rests on (score formula, playable constants, robot port, Maps with no refuel) before the simulation PRs build on them.

Requirements: none; this PR reads facts F-1, F-5, F-10 and F-11 ([technical spec, Facts to verify](../technical-spec.md#facts-to-verify-before-build)).

## Glossary rows

None; the spike exports nothing from `src/`.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
map   = loadClassicMap('maps/ndh.xp2')     // PR-03's loader, read-only
ship  = at(map.bases[0]); thrust 30 ticks; coast 120 ticks
assert ship moved with gravity; assert wall contact
shot  = fire(ship) toward a parked Ship; assert hit
record F-1, F-5, F-10, F-11 in this note
```

## Facts read

Filled in by the build: F-1, F-5, F-10, F-11 with upstream path and line. F-5 is "yes" if and only if the spike test passes with the ported constants (D-012). For PT-019 the build states the finding and a recommendation; the human decides at this PR's approval, which alone releases Simulate Ship flight (PR-09). "No fuel burn" triggers a realignment before PR-09, PR-10, PR-11, PR-12 or PR-15.
