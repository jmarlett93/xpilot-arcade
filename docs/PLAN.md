# XPilot Arcade — Launch Plan

Status: draft v1 (2026-11-28). v1 adds the OSS/hosted split, Fargate architecture, and licensing decisions.

## 0. Current state of XPilot (research summary)

| Line | Where | Status | License |
|---|---|---|---|
| XPilot Classic 4.5.5 | sourceforge.net/projects/xpilotgame, mirror github.com/ksoderbl/xpilot | Last release Jan 2010; mirror has CMake fixes (Apr 2026) | GPL-2.0-or-later |
| XPilot NG 4.7.x | xpilot.sourceforge.net | Dormant upstream; added polygon maps (`.xp2`), better collisions, auth | GPL-2.0-or-later |
| **XPilot Infinity** (renamed NG) | github.com/kekyo/xpilot-infinity | **Active**: 5.2–5.4 shipped Oct 2026. SDL3 client, **WASM browser client (WebGL 2)**, WebSocket listener, `npx xpilot-infinity` Node+WASM server | GPL-2.0-or-later |
| BloodsPilot | sourceforge.net/projects/bloodspilot | Historic fork; maintains the Python metaserver (meta2.xpilot.org) | GPL |
| WPilot | github.com/jfd/wpilot | Old HTML5/node proof of concept; not a physics-faithful port | MIT |
| XPilot-AI | xpilot-ai.org | Library for writing external bot controllers; used in academic research (GA, DCNN controllers on GitHub) | — |

xpilot.org is a stale 2010 site. The original metaserver (meta.xpilot.org) is retired. Community traffic is minimal. The one live codebase is **XPilot Infinity**, and it already runs in a browser. That changes our build-vs-fork math (see §1).

What's in the tree that we want to keep (all GPL, shipped in `lib/`):
- Maps: about 23 classic `.xp` maps (Blood's Music, New Dark Hell, Dodgers, Teamball, Tourmination, …). Infinity adds `.xp2` polygon maps.
- `shipshapes.txt` (vector ship hulls), `robots.txt` (190 lines, named bots such as Mad Max, Kryten, Marvin), `suibots.txt`
- `textures/*.ppm`, `sound/*.wav`, bitmap fonts
- Physics and gameplay in `src/server/`: `update.c` (per-frame integration), `collision.c`, `walls.c`, `shot.c`, `item.c`, `laser.c`, `asteroid.c`, `cannon.c`, `robot.c` + `robotdef.c` (about 2.7k lines of bot AI)

## 1. Options: clone, fork, or rewrite

### A. Fork XPilot Infinity, then skin and tune it
Fork upstream and add an "arcade" server preset (short rounds, item rain, robots on by default) plus a reskinned browser client.
- ➕ Days to playable, physics are exact, and it already runs over WebSocket and WASM.
- ➖ The C code is from 1991–2005 and hard to change. The Emscripten/SDL toolchain is heavy. Game feel is locked to the classic client UI. Hard to fit symphony's TS/Angular stack.

### B. Clean TypeScript rewrite with the C server as test oracle (recommended)
Port the simulation algorithm by algorithm into a deterministic, headless TS package. Run the real Infinity server beside it as the reference implementation and diff state frame by frame.
- ➕ Modern, testable code that fits symphony (Hapi realtime service and Angular client). Lets us change the game for arcade play while *proving* where we match classic physics and where we deliberately differ.
- ➖ Weeks of porting. Still GPL, because porting the algorithms and constants makes it a derivative work (we accept that and ship as GPL-2.0-or-later).

### C. Hybrid: WASM core now, TS later
Ship v0 with Infinity's Node+WASM server inside our realtime service and write a new arcade client in TS/WebGL. Then swap subsystems (map loader → physics → collisions → robots) to TS one at a time behind parity tests.
- ➕ Fastest path to something launchable and still ends at B.
- ➖ Two engines to maintain during the transition, and their protocol shapes leak into the new client.

**Recommendation: B, run in C's order.** Pin Infinity 5.4.0 as a git submodule under `reference/`. Build a headless harness that drives it with scripted inputs and records per-frame state (position, velocity, fuel, shots). The TS engine must reproduce those traces within tolerance before we start arcade-ifying. Assets load directly from the upstream files with no conversion, so they stay authoritative.

### Parity-test harness (how we "test and manage the algos")
1. `reference/`: the Infinity server built natively, launched with `-timeStep` fixed and the RNG seeded.
2. A recorder client connects over WebSocket, replays an input script (`thrust 30f, turn 12f, fire…`), and dumps JSONL snapshots.
3. `packages/sim`: the TS engine runs the same script against the same map and diffs its output with the reference.
4. Golden traces get committed. CI fails on drift. Arcade changes go behind named `ruleset` flags so `classic` stays bit-for-bit comparable.

Port order: map parser (`.xp`/`.xp2`) → ship kinematics and gravity → wall collision → shots and explosions (particle momentum transfer) → items → ball/treasure and teams → robots.

## 2. Humans or AIs in the originals?

**Both, but human multiplayer was the point.** XPilot (Bjørn Stabell and Ken Ronny Schouten, Univ. of Tromsø, 1991–92) is a client/server internet game. Servers were listed on a global metaserver, and a worldwide rating network ranked human pilots. Servers also ship **built-in robots** (`robot.c`, "default" robot type originally by Maurice Abraham, tuned by `minRobots`/`maxRobots`). They fill empty servers and leave as humans join. NG/Infinity add "suibots". Separately, **XPilot-AI** let researchers write external bot controllers, which led to a 2010 "Robots Cup" and later GA and deep-learning bots.

Implication for the arcade version: robots are a first-class feature. Port `robotdef.c` as the baseline bot (difficulty from its existing `para:` attack/defense values). Keep the bot interface pluggable so an XPilot-AI-style controller API can come later.

## 3. Web version and hosted product

Two layers with a hard boundary:

1. **The open-source game** (this repo, GPL-2.0-or-later, to be renamed): engine, game server, browser client, maps, robots, in-game spectator mode, per-match scoreboard. It's complete and playable on its own (`npx <new-name>`), not a crippled demo.
2. **The hosted product** (private, ours): party orchestration on Fargate, Redis leases and presence, hosted friend and company rooms, team leaderboards across sessions and seasons, spectator *events* (scheduling, invites, broadcast pages), billing, and later the Symphony team break-time integration.

```
[OSS repo] ──CI on release tag──▶ game-server image + client bundle (GPL artifacts, published)
                                          │ consumed as versioned artifacts
[Private infra]
  Fargate party task ┌────────────────────────────────────────────────┐
                     │ orchestrator (ours) ⇄ game-server container (GPL) │  ← separate processes
                     └────────────────────────────────────────────────┘
  Redis: room leases, presence     Postgres: teams, leaderboards, seasons, billing
  Web shell (ours) ── loads ──▶ game client bundle (GPL, served as-is with a source link)
  Later: Symphony API ── join token ──▶ party task ── results webhook ──▶ Symphony
```

### Boundary rules
- **The game runs as its own process.** It's a separate container or sidecar in the Fargate task. The orchestrator controls it over an internal admin socket, WebSocket or Redis, and never `import`s GPL packages into private services. Under GPLv2, server-only code carries no publication duty either way, but a process boundary keeps us safe if we ever ship on-prem or self-hosted to a customer (that is distribution).
- **One source for the OSS repo and the deployed build.** Private infra only deploys artifacts built by OSS CI from a tagged release, so we can always show exactly which source is running, and upstream fixes reach the hosted product for free.
- **The client bundle is distributed.** Browsers download it, so its corresponding source must be public. Serve only bundles built from tagged OSS releases, and put a "source" link in the game's about screen. The surrounding web shell is ours.
- **Integration contracts are ours.** The join-token and results schemas (`{roomId, playerId, teamId, displayName, exp}` in, `{roomId, matchId, scores[], teams[]}` out) are written fresh and can be MIT or proprietary. The game server only implements the open protocol side.
- **Keep the rendered game generic.** No product branding or paid-feature logic inside the GPL tree, only hooks (auth verifier, results webhook URL, spectator token) that any host can configure.

### Game-side technical notes
- **Netcode.** Server-authoritative at a fixed tick (Classic defaults to 14 FPS, NG/Infinity to 60. Arcade target: 60 Hz sim, snapshots at 30 Hz). The client sends input bitfields per tick and the server broadcasts delta snapshots. The client predicts its own ship and interpolates everyone else 100 ms behind.
- **Spectators.** These are read-only snapshot subscribers with a free camera and player follow. Hosts can fan out snapshots (e.g. a relay per event) without loading the sim.
- **Rooms.** One game-server process per party/room. The orchestrator owns lifecycle (start, health, drain, stop) and the Redis lease. Robots top up rooms to N ships.
- **Auth.** The host issues a short-lived JWT, and the game server verifies it with a configured public key. There are no accounts in the game.
- **Arcade design.** 3-minute rounds, drop-in/drop-out, team modes, keyboard, gamepad, and touch (twin-stick) controls, a curated map rotation (Dodgers, Teamball, Blood's Music), and item rain.

## 4. Licensing and monetization

Engineering reading of the GPL, **not legal advice**. Get a short review from an OSS-licensing lawyer before taking payment.

- **Decision: stay on GPL-2.0-or-later, not AGPL.** It matches upstream and leaves server-side modifications unpublished if we choose. (We plan to publish them anyway.)
- Charging for hosting, private rooms, and team or company features is permitted. Anyone else may also host the OSS game. We sell hosting, convenience, and the team experience, not the code.
- Upstream copyright notices and credits stay. Code derived from XPilot can't be relicensed. Outside contributions arrive under the GPL, so no CLA is needed while paid features live in separate private code.
- **Name:** the project will be renamed before launch, and the hosted product gets its own brand ("<Name>, based on XPilot") rather than implying it is official XPilot. Check trademarks for the chosen name, and avoid confusion with the unrelated xPilot flight-sim client.

## 5. Phased roadmap

| Phase | Deliverable | Exit criteria |
|---|---|---|
| 0 | This repo, plan, `reference/` submodule, native reference build in CI | `reference` server runs headless in CI |
| 1 | Asset loaders (`.xp`, `.xp2`, shipshapes, robots.txt) in `packages/assets` | All 23 classic maps parse; snapshot tests |
| 2 | `packages/sim` kinematics, gravity, walls + trace recorder | Golden traces match within 1e-6 for 600 frames |
| 3 | Shots, explosions, items, ball; robots port | Bot-vs-bot match traces match reference |
| 4 | `apps/server` (Node WS, rooms, admin socket, auth/results hooks) + `apps/client` (Canvas/WebGL) | 8 players + bots, <50 ms server tick budget |
| 4b | CI release pipeline: tagged game-server image + client bundle | Private infra deploys only tagged artifacts |
| 5 | Arcade ruleset, team modes, spectator mode, touch/gamepad | Playtest |
| 6 (private) | Hosted product: Fargate party tasks, Redis leases, team leaderboards, spectator events, billing | Paid friend and company rooms live |
| 7 (private) | Symphony team break-time integration | Launch inside a Symphony event |

## 6. Open questions
- Do we upstream improvements to Infinity (e.g. a headless trace mode)? Recommended, since it's cheap goodwill and kekyo is active.
- New project name (blocks repo rename, package names, and branding).
- ~~AGPL vs GPL~~: decided GPL-2.0-or-later (§4).
- Does symphony want one generic "game plug-in" contract (tennis, xpilot, future games)?
