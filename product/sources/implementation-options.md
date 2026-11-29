# Implementation options considered

Notes from 2026-11-28 planning. Input for technical specs, not product requirements.

## Options

- **A. Fork XPilot Infinity, then skin and tune it.** Days to playable and exact
  physics, but 1991–2005 C code, a heavy Emscripten/SDL toolchain, and a classic client
  UI that is hard to evolve.
- **B. Clean TypeScript rewrite with Infinity as the reference implementation.** Port
  algorithm by algorithm into a deterministic, headless TS simulation. Modern and
  testable, and still GPL because the ported algorithms and constants make it a
  derivative work. Weeks of porting.
- **C. Hybrid.** Ship first on Infinity's Node+WASM server with a new client, then
  replace subsystems with TS one at a time.

Chosen direction: B, built in C's order, with XPilot Infinity 5.4.0 as the reference.

## Parity harness idea (not in the core-game-mvp PRD)

`core-game-mvp` dropped CI parity (core-game-mvp D-1.3, D-2.1). The idea, kept for
later:

1. Build the Infinity server natively with a fixed `-timeStep` and a seeded RNG.
2. A recorder client replays an input script over WebSocket and dumps per-frame JSONL
   snapshots (position, velocity, fuel, shots).
3. The TS simulation runs the same script and map and diffs its output with the
   reference. Golden traces are committed, and CI fails on drift.
4. Arcade changes sit behind a named `ruleset` so `classic` stays comparable.

Suggested port order: map parser (`.xp`/`.xp2`) → ship kinematics and gravity → wall
collision → shots and explosions → Items → ball/treasure and teams → Robots.

## Robots

Port `robotdef.c` as the baseline Robot, with difficulty from its `para:`
attack/defense values. Keep the Robot interface pluggable so an XPilot-AI-style
controller API can come later.
