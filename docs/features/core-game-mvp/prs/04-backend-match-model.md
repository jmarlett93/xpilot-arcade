# Model the Match

Status: planned

## Changed since v1

- Changed: owns the whole Robot row; exports `steerRobot` with a no-op body that PR-11 fills (Glossary rows, Nominal flow)
- Added: the Robot count check (AC-robots-fill) is verified here (Checks)

Before: Classic Maps load, but there is no Match, Player, Robot or Ship.
After: `createMatch` holds Players (present or held), Robots and Ships; `stepMatch` advances the tick and tops Robots up to max(0, Robot Target − Players); `buildSnapshot` lists only `flying` Ships; `steerRobot` exists and returns no controls.
See it: `node --test src/simulation/match.test.ts`: a Player at the limit is refused and Robot counts follow Players.
Files: planned: `src/simulation/match.ts`, `ship.ts`, `robot.ts`, `scoreboard.ts`, `src/protocol/game-message.ts` (Snapshot only), tests
Checks: planned: `npm run check` (includes AC-robots-fill)

Area: backend. Depends on: Load the bundled Classic Maps (PR-03).

## Slice of the end state

Hold one Match with its Players, Robots and Ships, enforce the Player Limit and Robot Target counts, and build the Snapshot and Scoreboard views every later PR sends.

Requirements: `MODEL-match` ([technical spec](../technical-spec.md)).

## Glossary rows

Match, Player, Ship, Robot (all of it, including `steerRobot` as a no-op), Snapshot, Scoreboard (split).

## Overview facets

- [Match](../architecture-overview.md#match)
- [Player](../architecture-overview.md#player)

## Nominal flow

```text
stepMatch(match, inputs):
  tick += 1
  for ship flying: stepShip(ship, input)      // PR-04: move by velocity, clamp fuel; PR-09 adds forces
  topUpRobots(match, robotTarget)             // newest Robot leaves first
steerRobot(robot, match) -> no controls        // PR-11 fills the body
buildSnapshot(match, shipId) -> flying ships only, integer positions, self { fuel, shieldOn, items, life, respawnInMs? }
```
