# Steer Robots to fly and fight

Status: planned

Before: Robots fill the Match to the Robot Target but sit still at their bases.
After: Robots take names from `robots.txt`, fly, avoid walls and attack the nearest Ship; the newest Robot leaves first when a Player joins.
See it: `npm start -- --map ndh --robot-target 4`, join, and watch four named Robots hunt you.
Files: planned: `src/simulation/robot.ts`, robot tests; Robot names read where the Match is created
Checks: planned: `npm run build && npm run check`

Area: backend. Depends on: Resolve Dogfight Kills and Respawns (PR-10).

## Slice of the end state

Make the Robots that fill the Match fly, avoid walls and attack the nearest Ship with a reduced port of the classic default robot, named from the bundled `robots.txt`.

Requirements: `BEHAVIOR-top-up-robots` ([technical spec](../technical-spec.md)).

## Glossary rows

Robot (split).

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
steerRobot(robot, match) -> PlayerInput-like controls:
  target = nearest flying Ship ; avoid wall ahead (turn away)
  aim at target ; thrust when slow ; fire when aligned
```
