# Resolve Dogfight Kills and Respawns

Status: planned

Before: Ships can be destroyed but nobody scores and destroyed Ships never come back.
After: each destruction gives its pilot a Death and the other Ship's pilot a Kill, Scores follow Infinity's formula (F-1), the Scoreboard message updates within a second, and the Ship respawns at a free or least recently used base with its Score.
See it: two Node test clients join; one destroys the other; both see the Scoreboard change within 1 s.
Files: planned: `src/simulation/dogfight.ts`, `scoreboard.ts`, `ship.ts` (respawn), tests, one integration test
Checks: planned: `npm run build && npm run check`

Area: backend. Depends on: Simulate Ship flight (PR-09), Admit and reconnect Players over Game Messages (PR-07).

## Slice of the end state

Credit each destruction as a Death and, when another Ship caused it, a Kill, score it with classic XPilot scoring, and respawn the Ship at a base with its Score kept.

Requirements: `BEHAVIOR-resolve-dogfight-kills` ([technical spec](../technical-spec.md)).

## Glossary rows

Dogfight, Respawn, Score, Kill, Death.

## Overview facets

- [Scoreboard](../architecture-overview.md#scoreboard)

## Nominal flow

```text
resolveDogfightHits(match) -> [{ victim, killer? }]
for each: recordDeath(victim) ; if killer && killer != victim: recordKill(killer) ; scoreKill(killer, victim)
  destroyShip(victim) ; respawnAtTick = tick + delay
respawnShip(ship): base = free ?? leastRecentlyUsed ; full fuel ; life = flying
```
