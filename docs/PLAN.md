# XPilot Arcade — Launch Plan

Status: draft v0 (2026-11-28)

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

## 3. Web version as an optional game in Symphony

Symphony apps (BreakTimerr) already has the right shape: an Angular 21 shell, a Hapi API for identity, events, admission, and payments, and a **separate Hapi realtime service running an authoritative fixed-step simulation** over WebSocket, plus Redis presence/leases and Postgres. XPilot Arcade slots in as a second game next to tennis.

```
symphony web (Angular, MIT) ──lazy route /games/xpilot──▶ <xpilot-arcade> client bundle (GPL, separate artifact)
      │                                                          │  WebSocket (binary, inputs ↑ / snapshots ↓)
symphony api (Hapi) ── signed join token (event, player, room) ──▶ xpilot-arcade realtime (Node, GPL, own deployable)
      ▲                                                          │
      └──────────────── results webhook (scores, winners) ◀──────┘
```

- **License boundary.** Symphony is MIT, and the arcade is GPL. Keep them as separate programs talking over network protocols and postMessage: separate repo, separate deployable, client loaded as its own bundle (web component or iframe), no GPL code compiled into the symphony bundle. Symphony only owns the *integration contract* (`join token` + `results` schema), which can live in an MIT `@symphony/game-contract` package. (Engineering guidance, not legal advice.)
- **Netcode.** Server-authoritative at a fixed tick (Classic defaults to 14 FPS, NG/Infinity to 60. Arcade target: 60 Hz sim, snapshots at 30 Hz). The client sends input bitfields per tick and the server broadcasts delta snapshots. The client predicts its own ship and interpolates everyone else 100 ms behind. XPilot was built for 1990s internet lag, so its physics tolerate this well.
- **Rooms.** Each symphony event gets a room. Redis leases pin a room to one realtime instance, the same pattern as tennis parties. Robots top up rooms to N ships.
- **Auth.** Symphony issues a short-lived JWT with `{eventId, playerId, displayName, roomId}`, and the arcade server verifies it with a shared public key. No accounts in the arcade service.
- **Arcade design.** 3-minute rounds, drop-in/drop-out, keyboard, gamepad, and touch (twin-stick) controls, a curated map rotation (Dodgers, Teamball, Blood's Music), item rain, and a scoreboard posted back to symphony.
- **Standalone too.** The same server runs on its own (`npx xpilot-arcade`) for OSS users without symphony. Symphony integration is an optional adapter.

## 4. Phased roadmap

| Phase | Deliverable | Exit criteria |
|---|---|---|
| 0 | This repo, plan, `reference/` submodule, native reference build in CI | `reference` server runs headless in CI |
| 1 | Asset loaders (`.xp`, `.xp2`, shipshapes, robots.txt) in `packages/assets` | All 23 classic maps parse; snapshot tests |
| 2 | `packages/sim` kinematics, gravity, walls + trace recorder | Golden traces match within 1e-6 for 600 frames |
| 3 | Shots, explosions, items, ball; robots port | Bot-vs-bot match traces match reference |
| 4 | `apps/server` (Node WS, rooms) + `apps/client` (Canvas/WebGL) | 8 players + bots, <50 ms server tick budget |
| 5 | Arcade ruleset, touch/gamepad, polish | Playtest |
| 6 | Symphony adapter: join tokens, lazy route, results webhook | Launch inside a symphony event |

## 5. Open questions
- Do we upstream improvements to Infinity (e.g. a headless trace mode)? Recommended, since it's cheap goodwill and kekyo is active.
- Do we pick AGPL-3.0-or-later for the hosted server? It's compatible with GPL-2.0-or-later and keeps hosted forks open.
- Does symphony want one generic "game plug-in" contract (tennis, xpilot, future games)?
