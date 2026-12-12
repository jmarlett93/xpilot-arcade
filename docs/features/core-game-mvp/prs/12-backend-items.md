# Spawn and apply Items

Status: planned

Before: Maps declare item options but no Item ever appears.
After: fuel, tank, wide angle, rear shot, afterburner and armor appear per the Map's options and change the Ship that touches them; other kinds never spawn and are logged once.
See it: `node --test src/simulation/item.test.ts`: a 10,000-tick `ndh` run spawns only the six kinds; `dodgers-robots` spawns none.
Files: planned: `src/simulation/item.ts`, `match.ts` (step body), tests
Checks: planned: `npm run check`

Area: backend. Depends on: Simulate Ship flight (PR-09).

## Slice of the end state

Spawn exactly six Item kinds at the rates the Map's item options give, and apply each kind's classic effect on pickup.

Requirements: `BEHAVIOR-spawn-and-apply-items` ([technical spec](../technical-spec.md)).

## Glossary rows

Item.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
spawnItems(match): per kind in six, chance from map.itemOptions ; place on free cell
pickUpItem(ship, item): fuel+ | capacity+ | sideShots | rearShot | thrust+ | armor+ (clamped to classic max)
```
