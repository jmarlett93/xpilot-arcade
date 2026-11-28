# Current Product State

> This document describes the product as it exists today. Proposed behavior
> belongs in a product PRD, not here.

## Product summary

Planning only. `xpilot-arcade` (working name, to be renamed) is a public,
GPL-2.0-or-later repository for a browser-first arcade remake of XPilot. No
game code, build, or hosted service exists yet.

## Current capabilities

None. The repository holds a README, the GPL-2.0 license, and the launch plan
in [`docs/PLAN.md`](../docs/PLAN.md).

## Current users and roles

None yet. Personas are not confirmed; see `PERSONAS.md`.

## Current constraints and known gaps

- License: GPL-2.0-or-later, the same as upstream XPilot. Staying off AGPL is
  decided (PLAN §4).
- The reference implementation is XPilot Infinity 5.4.0
  (github.com/kekyo/xpilot-infinity, GPL-2.0-or-later). It is active as of
  October 2026 and already ships a WASM browser client and a WebSocket server.
- Original assets (maps, ship shapes, robot definitions, textures, sounds) are
  GPL files in the upstream tree.
- The hosted party product (Fargate, Redis, team leaderboards, billing) is
  private and stays out of this repository. Its game-side boundary is in
  PLAN §3.
- The project name is not yet chosen.

## Source documents

- [`docs/PLAN.md`](../docs/PLAN.md): research, options, architecture, licensing, roadmap
- [`product/roadmap.md`](roadmap.md)
