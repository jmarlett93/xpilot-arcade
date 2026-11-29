# Load the bundled Classic Maps

Status: planned

Before: the 12 Classic Map files sit in `maps/` but nothing reads them.
After: `loadClassicMap` turns each of the 12 files into a `ClassicMap`, reports each unsupported object kind once, and throws `ClassicMapLoadError` naming a bad file.
See it: `node --test src/simulation/classic-map.test.ts` loads all 12 Maps and lists the skipped kinds for `ndh`.
Files: planned: `src/simulation/classic-map.ts`, `src/simulation/classic-map.test.ts`; deletes the PR-01 placeholder test
Checks: planned: `npm run check`

Area: backend. Depends on: Create the project skeleton with checks and bundled Maps (PR-01).

## Slice of the end state

Turn every bundled `.xp`, `.xp2` and `.xpd` file into one `ClassicMap`, or fail with an error naming the file.

Requirements: `MODEL-classic-map` ([technical spec](../technical-spec.md)).

## Glossary rows

Classic Map.

## Overview facets

- [Classic Map](../architecture-overview.md#classic-map)

## Nominal flow

```text
loadClassicMap(nameOrPath):
  bytes = read(resolve(nameOrPath))      // file read at the edge; parsers stay pure
  ext .xpd -> unpackXpdMap -> parseXp2Map ; .xp2 -> parseXp2Map ; .xp -> parseXpMap
  -> { map: ClassicMap, skipped: [{ kind, count }] } or throw ClassicMapLoadError(path, line?)
```
