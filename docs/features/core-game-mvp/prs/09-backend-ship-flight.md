# Simulate Ship flight

Status: planned

Before: Ships sit at their bases; Player Input has no effect beyond being stored.
After: Ships thrust, turn, fall under gravity, crash or bounce on walls, wrap at edges, fire shots that hit, and refuel at fuel stations; the Game Server logs `match.tick-lag` once a minute.
See it: `node --test src/simulation/ship.test.ts`: a coasting Ship accelerates with gravity and two seeded 600-tick runs match exactly.
Files: planned: `src/simulation/ship.ts`, `match.ts` (step body), shot and explosion helpers, tests; `src/server/game-server.ts` tick-lag line; deletes `spikes/`
Checks: planned: `npm run build && npm run check`

Area: backend. Depends on: Spike Ship flight on the ndh Map (PR-02), Start the Game Server with one command (PR-05).

## Slice of the end state

Move Ships, shots and explosions at 60 ticks per second under thrust, turning, Map gravity and walls, and spend and regain fuel, using constants the spike read from XPilot Infinity.

Requirements: `BEHAVIOR-simulate-ship-flight` ([technical spec](../technical-spec.md)).

## Glossary rows

None new; changes the bodies of `stepShip`, `destroyShip` and `stepMatch` (rows owned by PR-04) without adding exports.

## Overview facets

- [Ship](../architecture-overview.md#ship)

## Nominal flow

```text
stepShip(ship, input, map):
  heading += turn ; if thrust && fuel>0: v += power*dir ; fuel -= burn
  v += gravity(map, pos) ; pos += v ; wrap or collide(walls) -> bounce | destroyShip
  near fuel station: fuel = min(cap, fuel + rate)
shots: move ; hit flying Ship -> damage ; explosion radius -> damage
```
