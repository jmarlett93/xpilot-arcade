# Pull Request Sequence

Status: planned

Twenty pull requests deliver the core game MVP's 21 requirements. Each PR has one area, one display name, and the glossary rows it may export. Nothing is built yet; this sequence awaits the PR sequence approval checkpoint.

## Ordering rationale

- **Skeleton first (infrastructure exception).** The repository has no package, build, tests or CI, so nothing else can be checked until Create the project skeleton with checks and bundled Maps (PR-01) lands. It also vendors the 12 Classic Maps, which the spike and every simulation check read.
- **The spike is the first simulation PR.** Spike Ship flight on the ndh Map (PR-02) reads F-1, F-5, F-10 and F-11 and settles PT-019. Simulate Ship flight (PR-09), and through it Dogfight, Robots and Items, wait for it. Following the approved spec, the Map loader, Match model, Game Server, Join Tokens, join path, results, README and release do not wait for it.
- **Backend before frontend.** The frontend PRs consume the Game Message protocol and need a running Game Server for their Playwright checks, so they start after Admit and reconnect Players over Game Messages (PR-07). No frontend PR leads, so no no-op endpoint note is needed.
- **Check-driven dependencies.** Some PRs wait for more than their requirements' `Depends on` lines because an acceptance check needs a later piece: Ship flight waits for the Game Server loop (tick-lag log), Dogfight waits for the join path (two-client Scoreboard check), Robots wait for Dogfight (Kill count), Match view waits for Dogfight (scripted death and respawn), and Release waits for the Source Link (tag URL in the bundle).
- **Infrastructure last.** Release, README and Demo Server come last. The Demo Server is last of all and blocked on Q-demo-host (D-008).
- **Parallel where dependencies allow.** See Parallel groups below; the longest chain is 01 → 03 → 04 → 05 → 06 → 07 → 13 → 14 → 17 → 18 → 19.

## Dependency graph

![Pull request dependency graph](diagrams/pr-sequence.svg)

Source: [`diagrams/pr-sequence.json`](diagrams/pr-sequence.json). The drawing omits two edges implied by others: Start the Game Server with one command (PR-05) → Publish Release Artifacts from a tag (PR-18), and Show the join and connection screens (PR-13) → Make menus keyboard and screen-reader accessible (PR-16). The table below lists every edge. The graph is acyclic: every PR depends only on lower-numbered PRs.

### Parallel groups

| Wave | PRs that can build together once earlier waves merge |
| --- | --- |
| 1 | 01 |
| 2 | 02, 03 |
| 3 | 04 (02 may still be running) |
| 4 | 05 |
| 5 | 06, 09 (09 also needs 02) |
| 6 | 07, 12 |
| 7 | 08, 10, 13 |
| 8 | 11, 14, 15 |
| 9 | 16, 17 |
| 10 | 18 |
| 11 | 19; 20 blocked |

## Sequence table

| PR | Display name | Area | Depends on | PR note |
| --- | --- | --- | --- | --- |
| PR-01 | Create the project skeleton with checks and bundled Maps | infrastructure | none | [prs/01-infra-project-skeleton.md](prs/01-infra-project-skeleton.md) |
| PR-02 | Spike Ship flight on the ndh Map | backend | PR-01 | [prs/02-backend-ship-flight-spike.md](prs/02-backend-ship-flight-spike.md) |
| PR-03 | Load the bundled Classic Maps | backend | PR-01 | [prs/03-backend-classic-maps.md](prs/03-backend-classic-maps.md) |
| PR-04 | Model the Match | backend | PR-03 | [prs/04-backend-match-model.md](prs/04-backend-match-model.md) |
| PR-05 | Start the Game Server with one command | backend | PR-04 | [prs/05-backend-game-server-start.md](prs/05-backend-game-server-start.md) |
| PR-06 | Verify Join Tokens | backend | PR-05 | [prs/06-backend-join-tokens.md](prs/06-backend-join-tokens.md) |
| PR-07 | Admit and reconnect Players over Game Messages | backend | PR-06 | [prs/07-backend-join-and-reconnect.md](prs/07-backend-join-and-reconnect.md) |
| PR-08 | Deliver Match results to the Results Webhook | backend | PR-07 | [prs/08-backend-results-outbox.md](prs/08-backend-results-outbox.md) |
| PR-09 | Simulate Ship flight | backend | PR-02, PR-05 | [prs/09-backend-ship-flight.md](prs/09-backend-ship-flight.md) |
| PR-10 | Resolve Dogfight Kills and Respawns | backend | PR-09, PR-07 | [prs/10-backend-dogfight-scoring.md](prs/10-backend-dogfight-scoring.md) |
| PR-11 | Steer Robots to fly and fight | backend | PR-10 | [prs/11-backend-robots.md](prs/11-backend-robots.md) |
| PR-12 | Spawn and apply Items | backend | PR-09 | [prs/12-backend-items.md](prs/12-backend-items.md) |
| PR-13 | Show the join and connection screens | frontend | PR-07 | [prs/13-frontend-client-screens.md](prs/13-frontend-client-screens.md) |
| PR-14 | Send Player Input from rebindable keys | frontend | PR-13 | [prs/14-frontend-player-input.md](prs/14-frontend-player-input.md) |
| PR-15 | Render the Match view | frontend | PR-13, PR-10 | [prs/15-frontend-match-view.md](prs/15-frontend-match-view.md) |
| PR-16 | Make menus keyboard and screen-reader accessible | frontend | PR-14 | [prs/16-frontend-accessible-menus.md](prs/16-frontend-accessible-menus.md) |
| PR-17 | Show the Source Link | frontend | PR-14 | [prs/17-frontend-source-link.md](prs/17-frontend-source-link.md) |
| PR-18 | Publish Release Artifacts from a tag | infrastructure | PR-05, PR-17 | [prs/18-infra-tagged-release.md](prs/18-infra-tagged-release.md) |
| PR-19 | Document self-hosting in the README | infrastructure | PR-08, PR-18 | [prs/19-infra-self-hosting-readme.md](prs/19-infra-self-hosting-readme.md) |
| PR-20 | Run the Demo Server (blocked: Q-demo-host) | infrastructure | PR-18 | [prs/20-infra-demo-server.md](prs/20-infra-demo-server.md) |

## Sequence

### Create the project skeleton with checks and bundled Maps (PR-01)

- Meaning: Give every later PR a TypeScript package, build, test runner, CI workflow and the unchanged Classic Map files to check against.
- Area: infrastructure
- Requirements: `BEHAVIOR-build-and-check-project`
- Glossary rows owned: none (no glossary row has a module here); exports no TypeScript symbols
- Depends on: none
- Contract produced/consumed: Exposes: npm scripts `build`, `check`, `e2e`, `start` (runs `node dist/server/main.js`); the Game Server entry path `src/server/main.ts` → `dist/server/main.js` and `bin` `xpilot-arcade` pointing at it (PR-05 creates the file); the client bundle step (esbuild entry `src/client/main.ts`, static files from `src/client/` copied to `dist/client/`) that is a logged no-op until PR-13 adds the entry; the `SourceInfo` build constant (`version`, `sourceUrl`, `release: false` in development) injected through esbuild `define` for PR-17; Playwright `testDir: e2e` with no `webServer` (each spec starts its own Game Server). Consumes: nothing.
- Durable architecture docs/ADRs owned: maps/SOURCES.md` (upstream path, tag 5.4.0, sha256 and license per file). No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/01-infra-project-skeleton` from `feat/core-game-mvp` after its dependencies merge
- Verification access: Read-only `gh run list` / `gh run view` for this branch's checks workflow after the orchestrator pushes it. Consequence: check 1 is complete only after a hosted run passes; local commands are the pre-push evidence. No other live system.
- Acceptance checks: (1) BEHAVIOR-build-and-check-project check 1: the pull-request workflow runs build, check and e2e and passes on the skeleton. (2) BEHAVIOR-build-and-check-project check 2: `node --test` runs the placeholder test from `src/` (`.ts`, type stripping) and from the built `dist/` (`.js`). (3) Bundled assets: `sha256sum maps/*` (excluding `SOURCES.md`) matches the hashes recorded in `maps/SOURCES.md`; the `MODEL-classic-map` test of the same fact lands in PR-03.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/01-infra-project-skeleton-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-01.md` (v1)

### Spike Ship flight on the ndh Map (PR-02)

- Meaning: Read the facts the simulation rests on (score formula, playable constants, robot port, Maps with no refuel) before the simulation PRs build on them.
- Area: backend
- Requirements: none (facts F-1, F-5, F-10, F-11; PT-019)
- Glossary rows owned: none; the spike exports nothing from `src/`
- Depends on: Create the project skeleton with checks and bundled Maps (PR-01)
- Contract produced/consumed: Consumes: `maps/ndh.xp2` and the test runner from PR-01. Exposes: the facts table PR-09, PR-10 and PR-11 build on. No code contract.
- Durable architecture docs/ADRs owned: none. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/02-backend-ship-flight-spike` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems; reading upstream source at tag 5.4.0 (public GitHub) is allowed. Consequence: facts cite upstream path and line; nothing is verified against a running reference server.
- Acceptance checks: (1) Spike test: parse `ndh.xp2` walls, bases and gravity; one Ship thrusts, falls under gravity and meets a wall; one shot reaches a target Ship. Passes under `npm run check`. (2) Facts recorded in the PR note, each with source path and line at XPilot Infinity 5.4.0: F-1 score formula (kill transfer, crash penalty); F-5 whether ported constants give playable flight at 60 Hz (yes/no with the constants table); F-10 whether `src/server/robotdef.c` ports in reduced form; F-11 which of the 12 Maps have neither fuel stations nor Fuel Items. (3) PT-019: on Maps from F-11, choose "accept the drift" (state it in the PR note for the human) or "Ships on that Map do not burn fuel" (return it as a decision request; it changes `BEHAVIOR-simulate-ship-flight` and needs realignment before PR-09).
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/02-backend-ship-flight-spike-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-02.md` (v1)

### Load the bundled Classic Maps (PR-03)

- Meaning: Turn every bundled `.xp`, `.xp2` and `.xpd` file into one `ClassicMap`, or fail with an error naming the file.
- Area: backend
- Requirements: `MODEL-classic-map`
- Glossary rows owned: Classic Map (`ClassicMap`, `loadClassicMap`, `parseXpMap`, `parseXp2Map`, `unpackXpdMap`)
- Depends on: Create the project skeleton with checks and bundled Maps (PR-01)
- Contract produced/consumed: Exposes: `ClassicMap { name, width, height, edgeWrap, gravity, walls, bases, fuelStations, decor, itemOptions }`, the skipped-kind list, `ClassicMapLoadError` (private type, message only). Consumes: `maps/` from PR-01.
- Durable architecture docs/ADRs owned: architecture-overview.md "Classic Map". No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/03-backend-classic-maps` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: all evidence is `npm run check` output.
- Acceptance checks: (1) MODEL-classic-map check 1: each of the 12 files loads with at least one base, a non-empty wall set and `name` from `mapname`. (2) Check 2: a truncated `ndh.xp2` and a missing name each raise `ClassicMapLoadError` containing the path. (3) Check 3: loading `ndh` reports exactly one skipped entry per unsupported kind (cannons, wormholes); PR-05 turns each into one `map.object-skipped` log line and re-checks the line count. (4) Check 4: a test asserts `sha256` of each `maps/*` file equals `maps/SOURCES.md`.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/03-backend-classic-maps-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-03.md` (v1)

### Model the Match (PR-04)

- Meaning: Hold one Match with its Players, Robots and Ships, enforce the Player Limit and Robot Target counts, and build the Snapshot and Scoreboard views every later PR sends.
- Area: backend
- Requirements: `MODEL-match`
- Glossary rows owned: Match (`Match`, `createMatch`, `stepMatch`); Player (`Player`, `addPlayer`, `removePlayer`); Ship (`Ship`, `stepShip`, `destroyShip`); Robot (split) (`Robot`, `topUpRobots` only; `steerRobot` belongs to PR-11); Snapshot (`Snapshot`, `buildSnapshot`, `applySnapshot` (pure helper for the client)); Scoreboard (split) (`ScoreboardEntry`, `buildScoreboard` only; `renderScoreboard` belongs to PR-15)
- Depends on: Load the bundled Classic Maps (PR-03)
- Contract produced/consumed: Exposes: the Match, Player, Ship, Robot and `ScoreboardEntry` shapes in `MODEL-match`; Snapshot `{ type: "snapshot", tick, self, ships, shots, items, explosions }` per `CONTRACT-game-message` (shots, items, explosions empty until PR-09 and PR-12 fill them); `stepMatch(match, inputs)` pure and deterministic. Consumes: `ClassicMap` from PR-03.
- Durable architecture docs/ADRs owned: architecture-overview.md "Match"; architecture-overview.md "Player"; diagrams/match-domain-model. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/04-backend-match-model` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: all evidence is `npm run check` output.
- Acceptance checks: (1) MODEL-match check 1: adding a Player at the limit throws `PlayerLimitReached`, counting a held Player. (2) Check 2: after adding and removing Players, Robot count equals max(0, target − players). (3) Check 3: `Player` has no fields beyond those listed (type-level test). (4) Check 4: a `held` or `destroyed` Ship is absent from `buildSnapshot` output. (5) Check 5: fuel clamps at 0 and at capacity.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/04-backend-match-model-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-04.md` (v1)

### Start the Game Server with one command (PR-05)

- Meaning: Parse the Game Server Options, load the Map, run the Match loop, and serve the client files, the WebSocket upgrade and the Health Check on one port.
- Area: backend
- Requirements: `BEHAVIOR-start-game-server`
- Glossary rows owned: Game Server (`GameServer`, `startGameServer`, `stopGameServer`); Game URL (`formatGameUrl`); Health Check (`HealthStatus`, `handleHealthCheck`); Game Server Log (`logEvent`); Game Server Options (`GameServerOptions`, `parseGameServerOptions`); Robot Target (`GameServerOptions.robotTarget`, `--robot-target`); Player Limit (`GameServerOptions.playerLimit`, `--player-limit`); Results Webhook (`GameServerOptions.resultsWebhook`, `--results-webhook`); Results Interval (`GameServerOptions.resultsIntervalSeconds`, `--results-interval`); Room ID (`GameServerOptions.roomId`, `--room-id`); Verification Key (`loadVerificationKey`, `--verification-key`)
- Depends on: Model the Match (PR-04)
- Contract produced/consumed: Exposes: Game Server Options (eight flags, defaults per the spec), Health Check `GET /healthz`, Game Server Log line format and event names, the Game URL line, the `/play` upgrade with `ws` `maxPayload` 4 KiB handed to a connection handler (PR-07 supplies it; until then the socket is closed with 1008), SIGINT/SIGTERM → 503 then exit 0. Consumes: `loadClassicMap` (PR-03), `createMatch` and `stepMatch` (PR-04), the entry path and scripts from PR-01.
- Durable architecture docs/ADRs owned: architecture-overview.md "Today → After"; architecture-overview.md "Context"; architecture-overview.md "Game Server Options"; architecture-overview.md "Health Check"; diagrams/game-server-context. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/05-backend-game-server-start` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: the server is checked only as a local process.
- Acceptance checks: (1) BEHAVIOR-start-game-server check 1: unit tests of `parseGameServerOptions` for every default and failure; `--help` lists all eight options. (2) Check 2 (start part): the built binary starts on each of the 12 Maps and logs `server.started`, with one `map.object-skipped` line per skipped kind on `ndh`. The Join and Snapshot part of check 2 is carried to PR-07. (3) Check 3: a broken map file exits 1 with stderr containing its path. (4) Check 4: `GET /healthz` is 200 with exactly `status` and `version` in under 100 ms; `POST` is 405; during shutdown it is 503. (5) Check 5: raw requests for `/../package.json` and `/%2e%2e/package.json` get 404. (6) Check 6 (log over a Join and Leave has no Display Name) is carried to PR-07, where Join and Leave exist.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/05-backend-game-server-start-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-05.md` (v1)

### Verify Join Tokens (PR-06)

- Meaning: Accept a Join Token only when its Ed25519 signature, room and expiry check out, and never log the token.
- Area: backend
- Requirements: `CONTRACT-join-token`
- Glossary rows owned: Join Token (`JoinTokenClaims`, `verifyJoinToken`)
- Depends on: Start the Game Server with one command (PR-05)
- Contract produced/consumed: Exposes: `verifyJoinToken(token, key, roomId, now) → JoinTokenClaims | rejection reason`. Consumes: `loadVerificationKey` and `--room-id` from PR-05; `node:crypto` only, no JWT library.
- Durable architecture docs/ADRs owned: architecture-overview.md "Join Token". No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/06-backend-join-tokens` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems; tests use a generated key pair. Consequence: no Host platform is exercised.
- Acceptance checks: (1) CONTRACT-join-token check 1: valid token accepted; missing, wrong-signature, wrong-room, expired and `alg: none` rejected. (2) Check 3: a log capture over every case shows no token text. (3) Check 2 (two Joins with the same token both succeed) is carried to PR-07, where Joins exist.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/06-backend-join-tokens-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-06.md` (v1)

### Admit and reconnect Players over Game Messages (PR-07)

- Meaning: Let a browser Join over `/play` with the Game Message protocol, admit or refuse it in the fixed order, stream Snapshots and Scoreboards, and hold a dropped Player for the Reconnect Grace.
- Area: backend
- Requirements: `CONTRACT-game-message`, `BEHAVIOR-admit-players`, `STATE-player-connection`
- Glossary rows owned: Game Message (`ClientMessage`, `ServerMessage`, `encodeGameMessage`, `decodeGameMessage`); Protocol Version (`PROTOCOL_VERSION`); Join Request (`JoinRequest`, `sendJoinRequest` (pure helper for the client)); Join Refusal (`JoinRefusal`, `refuseJoin`); Welcome (`Welcome`, `sendWelcome`); Player Input (`PlayerInput`, `sendPlayerInput` (pure helper for the client), `applyPlayerInput`); Display Name (`DisplayName`, `validateDisplayName`); Join (`admitPlayer`); Leave (`leaveMatch`); Reconnect Grace (`holdPlayer`, `resumePlayer`, `expireHeldPlayer`); Resume Key (`ResumeKey`, `issueResumeKey` (`resumePlayer` as on Reconnect Grace))
- Depends on: Verify Join Tokens (PR-06)
- Contract produced/consumed: Exposes: the Game Message protocol (`src/protocol/`) the frontend consumes and may not edit; `scoreboard` messages on change at most every 500 ms; a removed-Player hook (`player.removed`) PR-08 attaches the outbox to. Consumes: `buildSnapshot`, `buildScoreboard`, `addPlayer`, `removePlayer` (PR-04); `verifyJoinToken` (PR-06); options, log and `/play` upgrade (PR-05).
- Durable architecture docs/ADRs owned: architecture-overview.md "Game Message protocol"; architecture-overview.md "Join flow"; architecture-overview.md "Player connection lifecycle"; diagrams/join-flow; diagrams/player-connection-states. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/07-backend-join-and-reconnect` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: all checks run against a local Game Server with a fake clock.
- Acceptance checks: (1) CONTRACT-game-message checks 1–5: Join gets `welcome` then a Snapshot within 1 s and `leave` closes; a bad first message → 1008; 10 s silence (fake clock) → 1008; a 5 KiB message closes; a wrong `protocol` → `protocol-mismatch`. (2) BEHAVIOR-admit-players check: with a key, missing, invalid and expired tokens → `not-admitted`; at the limit (held slot counted) → `server-full`; a 17-character name → `invalid-name`; a valid Join gets `welcome` and a Snapshot. (3) STATE-player-connection checks 1–3: resume at 14 s keeps Ship ID and Score and the Ship is absent from others' Snapshots meanwhile; rejoin at 16 s starts at Score 0; `leave` removes the Player from the next `scoreboard` message. (4) Carried from PR-05: start-game-server check 2 Join part (each of the 12 Maps: join with the test client and receive a Snapshot with at least one Ship) and check 6 (a log capture over a Join and Leave has no Display Name). (5) Carried from PR-06: join-token check 2 (two Joins with the same valid token both succeed as separate Players).
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/07-backend-join-and-reconnect-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-07.md` (v1)

### Deliver Match results to the Results Webhook (PR-08)

- Meaning: Send cumulative Player results to the Host's Results Webhook every Results Interval and once on shutdown, with retries, a bounded departed list and redacted logs.
- Area: backend
- Requirements: `STATE-results-outbox`
- Glossary rows owned: Results Outbox (`ResultsOutbox`, `startResultsOutbox`, `addDepartedPlayer`, `stopResultsOutbox`); Results Delivery (`ResultsDelivery`, `buildResultsDelivery`, `sendResultsDelivery`); Delivery Retry (log events `results.retry`, `results.dropped` (inside `sendResultsDelivery`))
- Depends on: Admit and reconnect Players over Game Messages (PR-07)
- Contract produced/consumed: Exposes: Results Delivery `POST` JSON `{ room, map, sequence, sentAt, reason, players: [{ playerId, name, kills, deaths, score, present }] }` to the Host platform. Consumes: removed-Player hook (PR-07), options and log (PR-05), Player and `joinId` (PR-04), `sub` as `playerId` (PR-06).
- Durable architecture docs/ADRs owned: architecture-overview.md "Results Delivery"; architecture-overview.md "Results Delivery flow"; diagrams/results-delivery-flow. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/08-backend-results-outbox` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems; a local HTTP stub and a fake clock. Consequence: no real Host platform is exercised.
- Acceptance checks: (1) STATE-results-outbox checks 1–9: exact body and row key sets, no Robot; deliveries at 60 s and 120 s and one `shutdown` delivery with exit 0; `--results-interval 10`; 500 → 3 `results.retry` + 1 `results.dropped`; a Player who leaves during an outage appears with `present: false` once after recovery; 257 departures leave 256 and one `results.departed-dropped`; no webhook leaves `departed` empty; a second SIGTERM exits at once with `error=forced-exit`; userinfo and query absent from log lines.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/08-backend-results-outbox-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-08.md` (v1)

### Simulate Ship flight (PR-09)

- Meaning: Move Ships, shots and explosions at 60 ticks per second under thrust, turning, Map gravity and walls, and spend and regain fuel, using constants the spike read from XPilot Infinity.
- Area: backend
- Requirements: `BEHAVIOR-simulate-ship-flight`
- Glossary rows owned: none new; changes the bodies of `stepShip`, `destroyShip` and `stepMatch` (rows owned by PR-04) without adding exports
- Depends on: Spike Ship flight on the ndh Map (PR-02), Start the Game Server with one command (PR-05)
- Contract produced/consumed: Exposes: Snapshot `shots` and `explosions` filled; `match.tick-lag max_ms=<n>` log line that PR-20's load check reads. Consumes: the spike's facts table (PR-02), Match and Ship (PR-04), Map `gravity`, `walls`, `fuelStations`, `edgeWrap` (PR-03), loop and log (PR-05).
- Durable architecture docs/ADRs owned: architecture-overview.md "Ship". No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/09-backend-ship-flight` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: flight feel is judged by tests and by the human at per-PR approval.
- Acceptance checks: (1) BEHAVIOR-simulate-ship-flight check 1: thrust raises speed along the heading and burns fuel; turning changes heading; gravity accelerates a coasting Ship; walls crash or bounce per Map option; a shot that reaches a Ship hits it; an explosion damages a Ship within its radius; edge wrap. (2) Check 2: a Ship parked at a fuel station gains fuel up to capacity; a respawned Ship has full fuel; at 0 fuel thrust leaves velocity unchanged apart from gravity. (3) Check 3: two runs with the same inputs and seed are identical after 600 ticks.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/09-backend-ship-flight-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-09.md` (v1)

### Resolve Dogfight Kills and Respawns (PR-10)

- Meaning: Credit each destruction as a Death and, when another Ship caused it, a Kill, score it with classic XPilot scoring, and respawn the Ship at a base with its Score kept.
- Area: backend
- Requirements: `BEHAVIOR-resolve-dogfight-kills`
- Glossary rows owned: Dogfight (`resolveDogfightHits`); Respawn (`respawnShip`; wire `respawnInMs` in Snapshot `self`); Score (`scoreKill`); Kill (`recordKill`); Death (`recordDeath`)
- Depends on: Simulate Ship flight (PR-09), Admit and reconnect Players over Game Messages (PR-07)
- Contract produced/consumed: Exposes: Kill, Death and Score updates on Players and Robots; `respawnInMs` in Snapshot `self`. Consumes: flight and destruction (PR-09), Scoreboard broadcast (PR-07), F-1 from PR-02.
- Durable architecture docs/ADRs owned: architecture-overview.md "Scoreboard". No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/10-backend-dogfight-scoring` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: local tests only.
- Acceptance checks: (1) BEHAVIOR-resolve-dogfight-kills check 1: A destroys B → A's Kills and B's Deaths rise by one, Scores move per the formula; a wall crash adds a Death only; a destroyed Ship is `flying` again after the delay with the same Score. (2) Check 2: with every base occupied, a respawn uses the least recently used base. (3) Check 3: two test clients see the Scoreboard change within 1 s of a Kill (AC-dogfight-score).
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/10-backend-dogfight-scoring-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-10.md` (v1)

### Steer Robots to fly and fight (PR-11)

- Meaning: Make the Robots that fill the Match fly, avoid walls and attack the nearest Ship with a reduced port of the classic default robot, named from the bundled `robots.txt`.
- Area: backend
- Requirements: `BEHAVIOR-top-up-robots`
- Glossary rows owned: Robot (split) (`steerRobot` only; `Robot` and `topUpRobots` belong to PR-04)
- Depends on: Resolve Dogfight Kills and Respawns (PR-10)
- Contract produced/consumed: Exposes: Robot behavior only. Consumes: `topUpRobots` (PR-04), flight (PR-09), Kills (PR-10), F-10 from PR-02.
- Durable architecture docs/ADRs owned: none. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/11-backend-robots` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: local seeded runs only.
- Acceptance checks: (1) BEHAVIOR-top-up-robots check 1 (AC-robots-fill): target 4, 0 Players → 4 Robots; 1 Player joins → 3 Robots, 4 Ships; that Player held → still 3; Player removed → 4. (2) Check 2: a seeded 3,600-tick run of 4 Robots on `ndh` records at least one Kill, and every Robot is at some point more than 500 world units from its spawn (distance may be retuned per F-10).
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/11-backend-robots-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-11.md` (v1)

### Spawn and apply Items (PR-12)

- Meaning: Spawn exactly six Item kinds at the rates the Map's item options give, and apply each kind's classic effect on pickup.
- Area: backend
- Requirements: `BEHAVIOR-spawn-and-apply-items`
- Glossary rows owned: Item (`Item`, `ItemKind`, `spawnItems`, `pickUpItem`; wire `items[]` and the six kind names)
- Depends on: Simulate Ship flight (PR-09)
- Contract produced/consumed: Exposes: Snapshot `items` filled; skipped item kinds as `item:<name>` for `map.object-skipped`. Consumes: `itemOptions` (PR-03), flight and contact (PR-09).
- Durable architecture docs/ADRs owned: none. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/12-backend-items` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: local tests only.
- Acceptance checks: (1) BEHAVIOR-spawn-and-apply-items check 1: per kind, pickup changes the Ship as stated. (2) Check 2: a 10,000-tick run on `ndh` spawns at least one Item and only the six kinds; the same run on `dodgers-robots` spawns none.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/12-backend-items-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-12.md` (v1)

### Show the join and connection screens (PR-13)

- Meaning: Give the browser client its name entry, joining, playing, refused, reconnecting and disconnected screens, driven only by Game Messages and socket events.
- Area: frontend
- Requirements: `STATE-client-screen`
- Glossary rows owned: none; client-internal modules only
- Depends on: Admit and reconnect Players over Game Messages (PR-07)
- Contract produced/consumed: Consumes: Game Message protocol (PR-07) including `sendJoinRequest` and `applySnapshot`; Game URL fragment `#token=`; the client build step (PR-01). Exposes: the playing screen with a canvas element that PR-15 draws into; the screen state PR-14 and PR-16 hook into.
- Durable architecture docs/ADRs owned: none. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/13-frontend-client-screens` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: Playwright runs against a local Game Server only.
- Acceptance checks: (1) STATE-client-screen check 1 (D-009): through a local delay proxy (50 ms each way) with Chromium throttled to 25/3 Mbit/s, page load to interactive name entry < 5 s and Join to the first frame of the playing screen after the first Snapshot < 2 s. (2) Check 2: with a token in the fragment the name field shows the token's name and is editable. (3) Check 3: the four refusal texts appear; "Server full" at the limit. (4) Check 4: reload within 15 s resumes with the same Score; after 16 s, Disconnected.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/13-frontend-client-screens-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-13.md` (v1)

### Send Player Input from rebindable keys (PR-14)

- Meaning: Turn held keys and the mouse into Player Input, and let the Player rebind every control in a Settings Panel the browser remembers.
- Area: frontend
- Requirements: `BEHAVIOR-send-player-input`
- Glossary rows owned: Control Binding (`ControlBinding`, `Control`, `loadControlBindings`, `saveControlBindings`, `rebindControl`; localStorage `controlBindings.v1`); Settings Panel (`openSettingsPanel`)
- Depends on: Show the join and connection screens (PR-13)
- Contract produced/consumed: Consumes: `PlayerInput` and `sendPlayerInput` (PR-07); the playing screen (PR-13). Exposes: the Settings Panel PR-16 audits and PR-17 adds a link to.
- Durable architecture docs/ADRs owned: none. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/14-frontend-player-input` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems; reading upstream source for F-2 is allowed. Consequence: local Playwright only.
- Acceptance checks: (1) BEHAVIOR-send-player-input check 1: unit test of the key-to-controls mapping. (2) Check 2: holding the thrust key sends the thrust bit; blur sends all-released. (3) Check 3 (AC-rebind): rebind thrust to `KeyW`, reload, hold `KeyW` → thrust bit; the Settings Panel lists every control with its key.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/14-frontend-player-input-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-14.md` (v1)

### Render the Match view (PR-15)

- Meaning: Draw the Map, Ships, shots, Items and the Scoreboard on a Canvas centered on the Player's Ship, with essential state as text and no flashing.
- Area: frontend
- Requirements: `BEHAVIOR-render-match-view`
- Glossary rows owned: Scoreboard (split) (`renderScoreboard` only; `ScoreboardEntry` and `buildScoreboard` belong to PR-04)
- Depends on: Show the join and connection screens (PR-13), Resolve Dogfight Kills and Respawns (PR-10)
- Contract produced/consumed: Consumes: `welcome.map`, Snapshots via `applySnapshot`, `scoreboard` messages (PR-04, PR-07); death and respawn (PR-10).
- Durable architecture docs/ADRs owned: none. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/15-frontend-match-view` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: local Playwright only.
- Acceptance checks: (1) BEHAVIOR-render-match-view check 1: after scripted fire, death and respawn the text-state region shows Score, fuel, shield and respawn texts. (2) Check 2: during a scripted explosion, an in-page sampler finds no more than 3 mean-luminance changes over 10% in any 1-second window. (3) Check 3: the Scoreboard lists Robots and Players with Kills, Deaths, Score. (4) Check 4: a Player named `<img src=x onerror=alert(1)>` appears literally and no `img` element is created. (5) Keep STATE-client-screen check 1 (PR-13) passing now that frames draw.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/15-frontend-match-view-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-15.md` (v1)

### Make menus keyboard and screen-reader accessible (PR-16)

- Meaning: Make everything outside the canvas usable by keyboard and screen reader at WCAG 2.2 AA contrast.
- Area: frontend
- Requirements: `BEHAVIOR-make-menus-accessible`
- Glossary rows owned: none
- Depends on: Send Player Input from rebindable keys (PR-14)
- Contract produced/consumed: Consumes: screens (PR-13) and Settings Panel (PR-14).
- Durable architecture docs/ADRs owned: none. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/16-frontend-accessible-menus` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: local Playwright only.
- Acceptance checks: (1) BEHAVIOR-make-menus-accessible check 1: `@axe-core/playwright` with `wcag2a`, `wcag2aa`, `wcag22aa` reports zero violations on name entry, each refusal, the Leave menu and the Settings Panel. (2) Check 2: a keyboard-only run (Tab, Enter, Escape) joins, opens the Settings Panel, rebinds a control and leaves.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/16-frontend-accessible-menus-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-16.md` (v1)

### Show the Source Link (PR-17)

- Meaning: Link the client to the exact source and license of the build it runs, on name entry and in the Settings Panel.
- Area: frontend
- Requirements: `BEHAVIOR-show-source-link`
- Glossary rows owned: Source Link (`SourceInfo`, `renderSourceLink`; build constants `sourceUrl`, `version`, `release`)
- Depends on: Send Player Input from rebindable keys (PR-14)
- Contract produced/consumed: Consumes: the `SourceInfo` build constant injected by PR-01 (`release: false` locally); PR-18 builds with `release: true` and checks the tag URL appears in the bundle.
- Durable architecture docs/ADRs owned: none. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/17-frontend-source-link` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: local Playwright only.
- Acceptance checks: (1) BEHAVIOR-show-source-link check (AC-source-link): Playwright finds both links on name entry and in the Settings Panel.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/17-frontend-source-link-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-17.md` (v1)

### Publish Release Artifacts from a tag (PR-18)

- Meaning: Turn a pushed `v<version>` tag into a GitHub Release carrying the Game Server tarball and the client zip, each pointing at the tag's source.
- Area: infrastructure
- Requirements: `BEHAVIOR-publish-tagged-release`
- Glossary rows owned: Release Artifact (`xpilot-arcade-<version>.tgz`, `xpilot-arcade-client-<version>.zip`)
- Depends on: Start the Game Server with one command (PR-05), Show the Source Link (PR-17)
- Contract produced/consumed: Exposes: Release Artifacts for Hosts and the Demo Server. Consumes: build scripts and `SourceInfo` define (PR-01), the Game Server entry (PR-05), the Source Link in the bundle (PR-17).
- Durable architecture docs/ADRs owned: architecture-overview.md "Release Artifacts"; architecture-overview.md "Release and hosting"; diagrams/release-and-hosting-topology. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/18-infra-tagged-release` from `feat/core-game-mvp` after its dependencies merge
- Verification access: Read-only `gh run view` and `gh release view` for the rc tag; pushing `v0.0.1-rc.1` only after a separate human approval naming that tag. Consequence: checks 1–3 stay open until that approval; a failed run leaves a tag to delete, which is its own approval.
- Acceptance checks: (1) BEHAVIOR-publish-tagged-release check 1: a `v0.0.1-rc.1` tag produces a release with both files. (2) Check 2: the built client in that release contains `tree/v0.0.1-rc.1` (AC-source-link). (3) Check 3: `npx --yes <tgz URL> --map ndh` on a runner with only Node 24 prints the Game URL (F-7). (4) Local and hosted: `npm pack --dry-run` lists compiled `dist/`, `maps/`, `robots.txt` and licenses locally; the hosted run on the rc tag passes.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/18-infra-tagged-release-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-18.md` (v1)

### Document self-hosting in the README (PR-19)

- Meaning: Tell a new Host how to start a Game Server, choose a Map, and use Join Tokens, the Results Webhook and the Health Check.
- Area: infrastructure
- Requirements: `BEHAVIOR-document-self-hosting`
- Glossary rows owned: none with a module or wire name (Host has no surface; this PR is where Hosts read about it)
- Depends on: Deliver Match results to the Results Webhook (PR-08), Publish Release Artifacts from a tag (PR-18)
- Contract produced/consumed: Consumes: options and `--help` (PR-05), Join Token format (PR-06), Results Delivery body and limits (PR-08), release URL pattern (PR-18).
- Durable architecture docs/ADRs owned: README.md` (root). No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/19-infra-self-hosting-readme` from `feat/core-game-mvp` after its dependencies merge
- Verification access: None for live systems. Consequence: check 2 is a human timed run recorded by the orchestrator, not by the builder.
- Acceptance checks: (1) BEHAVIOR-document-self-hosting check 1: a test compares the README options table with `--help`. (2) Check 2 (AC-selfhost-10min): a person new to the repository follows only the README on a clean machine and is playing in under 10 minutes, timed and recorded. Run it on an rc tag cut after PRs 09–17 merge.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/19-infra-self-hosting-readme-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-19.md` (v1)

### Run the Demo Server (PR-20)

- Meaning: Run a tagged release publicly behind a TLS proxy and prove with a load check that it holds 8 Players plus Robots for 30 minutes without desync.
- Area: infrastructure
- Requirements: `BEHAVIOR-run-demo-server`
- Glossary rows owned: Demo Server (deployment config (no TypeScript exports))
- Depends on: Publish Release Artifacts from a tag (PR-18)
- Contract produced/consumed: Consumes: Release Artifacts (PR-18), Health Check and `match.tick-lag` (PR-05, PR-09).
- Durable architecture docs/ADRs owned: deploy/demo-server/README.md. No ADR directory.
- Architecture draft sources: none (no domain run drafts in this run)
- Worktree branch intent: `core-game-mvp/20-infra-demo-server` from `feat/core-game-mvp` after its dependencies merge
- Verification access: none until Q-demo-host is answered; then only the chosen host's address, its Health Check and SSH or console access the human grants. Consequence: the PR stays blocked; no hosted check can run.
- Acceptance checks: (1) BEHAVIOR-run-demo-server check 1 (D-007): over 30 minutes with 8 scripted Players and Robot Target 12, `match.tick-lag` never exceeds 100 ms, no scripted Player goes more than 500 ms without a Snapshot except during a deliberate drop, no unplanned disconnects; mean downstream bytes per Player reported (F-8). (2) Check 2: a person plays from the public address for 5 minutes. (3) Local and hosted: the load check also runs against a local `npm start` server; the hosted config is validated on the chosen host.
- Packet: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/pull-requests/20-infra-demo-server-packet.md` (v1, candidate)
- Guidance manifest: `.pallas-agent-flow/runs/2026-11-28-core-game-mvp/guidance/PR-20.md` (v1)
- Status: blocked on Q-demo-host; planned last.

## Coverage

Every one of the 21 requirements has exactly one owning PR.

| Requirement | Owning PR |
| --- | --- |
| `BEHAVIOR-build-and-check-project` | Create the project skeleton with checks and bundled Maps (PR-01) |
| `MODEL-classic-map` | Load the bundled Classic Maps (PR-03) |
| `MODEL-match` | Model the Match (PR-04) |
| `BEHAVIOR-start-game-server` | Start the Game Server with one command (PR-05) |
| `CONTRACT-join-token` | Verify Join Tokens (PR-06) |
| `CONTRACT-game-message` | Admit and reconnect Players over Game Messages (PR-07) |
| `BEHAVIOR-admit-players` | Admit and reconnect Players over Game Messages (PR-07) |
| `STATE-player-connection` | Admit and reconnect Players over Game Messages (PR-07) |
| `STATE-results-outbox` | Deliver Match results to the Results Webhook (PR-08) |
| `BEHAVIOR-simulate-ship-flight` | Simulate Ship flight (PR-09) |
| `BEHAVIOR-resolve-dogfight-kills` | Resolve Dogfight Kills and Respawns (PR-10) |
| `BEHAVIOR-top-up-robots` | Steer Robots to fly and fight (PR-11) |
| `BEHAVIOR-spawn-and-apply-items` | Spawn and apply Items (PR-12) |
| `STATE-client-screen` | Show the join and connection screens (PR-13) |
| `BEHAVIOR-send-player-input` | Send Player Input from rebindable keys (PR-14) |
| `BEHAVIOR-render-match-view` | Render the Match view (PR-15) |
| `BEHAVIOR-make-menus-accessible` | Make menus keyboard and screen-reader accessible (PR-16) |
| `BEHAVIOR-show-source-link` | Show the Source Link (PR-17) |
| `BEHAVIOR-publish-tagged-release` | Publish Release Artifacts from a tag (PR-18) |
| `BEHAVIOR-document-self-hosting` | Document self-hosting in the README (PR-19) |
| `BEHAVIOR-run-demo-server` | Run the Demo Server (PR-20) |

Durable documentation, each assigned once:

| Document or facet | Owning PR |
| --- | --- |
| `maps/SOURCES.md` (upstream path, tag 5.4.0, sha256 and license per file) | PR-01 |
| architecture-overview.md "Classic Map" | PR-03 |
| architecture-overview.md "Match" | PR-04 |
| architecture-overview.md "Player" | PR-04 |
| diagrams/match-domain-model.json and .svg | PR-04 |
| architecture-overview.md "Today → After" | PR-05 |
| architecture-overview.md "Context" | PR-05 |
| architecture-overview.md "Game Server Options" | PR-05 |
| architecture-overview.md "Health Check" | PR-05 |
| diagrams/game-server-context.json and .svg | PR-05 |
| architecture-overview.md "Join Token" | PR-06 |
| architecture-overview.md "Game Message protocol" | PR-07 |
| architecture-overview.md "Join flow" | PR-07 |
| architecture-overview.md "Player connection lifecycle" | PR-07 |
| diagrams/join-flow.json and .svg | PR-07 |
| diagrams/player-connection-states.json and .svg | PR-07 |
| architecture-overview.md "Results Delivery" | PR-08 |
| architecture-overview.md "Results Delivery flow" | PR-08 |
| diagrams/results-delivery-flow.json and .svg | PR-08 |
| architecture-overview.md "Ship" | PR-09 |
| architecture-overview.md "Scoreboard" | PR-10 |
| architecture-overview.md "Release Artifacts" | PR-18 |
| architecture-overview.md "Release and hosting" | PR-18 |
| diagrams/release-and-hosting-topology.json and .svg | PR-18 |
| `README.md` (root) | PR-19 |
| `deploy/demo-server/README.md` | PR-20 |

Glossary rows: 44 of the 45 rows have a module or wire name, and each is owned by exactly one PR, except the two splits listed under Exceptions. Host has no surface and needs no owner; Document self-hosting in the README (PR-19) is where Hosts read about it.

## Exceptions and approvals

Each item needs the human's approval at this checkpoint.

1. **Infrastructure first (Skeleton, PR-01).** It is a blocking resource: no check can run without it. It also vendors `maps/` and owns `maps/SOURCES.md`, which `MODEL-classic-map` lists as a durable doc. The overview's code layout puts `maps/` in infrastructure, so it stays out of the backend Map PR. Consequence: Load the bundled Classic Maps (PR-03) only reads `maps/`.
2. **Client build step is a no-op until a client exists (PR-01).** The esbuild step logs "no client entry yet" until Show the join and connection screens (PR-13) adds `src/client/main.ts`, so the infrastructure PR adds no frontend file.
3. **The spike owns no requirement and no glossary row (PR-02).** It produces facts. Its code lives in `spikes/` and Simulate Ship flight (PR-09) deletes it. If F-5 reads "not playable", or PT-019 picks "Ships on that Map do not burn fuel", a realignment runs before PR-09.
4. **Carried checks.** These checks need the join path, so they run in Admit and reconnect Players over Game Messages (PR-07) instead of their own requirement's PR: start-game-server check 2 (the Join and Snapshot step for each Map) and check 6 (no Display Name in logs over Join and Leave), and join-token check 2 (two Joins, one token). Consequence: Start the Game Server with one command (PR-05) and Verify Join Tokens (PR-06) merge with those checks pending.
5. **Two glossary rows are split by symbol.** Robot: `Robot` and `topUpRobots` belong to Model the Match (PR-04), and `steerRobot` belongs to Steer Robots to fly and fight (PR-11). Scoreboard: `ScoreboardEntry` and `buildScoreboard` belong to PR-04 (backend), and `renderScoreboard` belongs to Render the Match view (PR-15, frontend), because the row names modules in two areas. Recommended: split these rows at the next realignment (for example a "Scoreboard view" row).
6. **The Snapshot row is owned by the Match model PR.** `MODEL-match` check 4 tests `buildSnapshot`, so Model the Match (PR-04) creates the Snapshot type and functions in `src/protocol/game-message.ts`, and PR-07 adds the other Game Messages to the same file.
7. **Client helpers on backend protocol rows.** `sendJoinRequest`, `sendPlayerInput` and `applySnapshot` are on backend-owned rows in `src/protocol/`. The backend exports them as pure helpers, and the frontend calls them without editing `src/protocol/`.
8. **Bodies grow across PRs.** `stepShip`, `destroyShip` and `stepMatch` start minimal in PR-04, and Ship flight, Dogfight, Robots and Items change their bodies without adding exports.
9. **"First drawn Snapshot" (client-screen check 1).** PR-13 measures to the first frame of the playing screen after the first Snapshot. Render the Match view (PR-15) must keep the check passing once real drawing lands.
10. **README check 2 runs late.** The timed 10-minute self-host run needs a release tag that includes PRs 09–17. PR-19 may merge with check 1 green and check 2 recorded when that run happens, if the human approves.

## Risks and blockers

- **Blocked: Run the Demo Server (PR-20)** waits for Q-demo-host (provider, domain, who pays). Smallest action that clears it: the human answers Q-demo-host; the orchestrator then issues packet v2 with verification access for that host.
- **F-5 (playable flight) is the largest unknown.** The spike reads it first. A "not playable" result reaches PR-09, PR-10, PR-11, PR-12 and PR-15 and triggers a realignment.
- **PT-019:** on Maps with neither fuel stations nor Fuel Items (likely `circle2`, `dodgers-legacy`, `dodgers-robots`), Ships can end up drifting. The spike picks "accept the drift" (told to the human in its PR note) or returns a requirement change.
- **PR-07 is the largest PR:** three requirements, 11 rows and three carried checks. It is bundled because the checks of its requirements need one another. Reviewers should expect about twice the size of the others.
- **Long serial backbone.** 01 → 03 → 04 → 05 → 06 → 07 gates all frontend work. Simulation (02, 09, 12) runs beside it.
- **External actions.** Release check 1 pushes `v0.0.1-rc.1` and creates a public GitHub Release. That needs its own human approval naming the tag. Q-name stays open, so artifacts carry the placeholder `xpilot-arcade`.
- **PT-020 (non-blocking):** the approved client-screen check keeps the Chromium throttle. Dropping it needs a realignment.
- **Release-and-hosting diagram labels** flagged in PT-review-2 are fixed by Publish Release Artifacts from a tag (PR-18), the diagram's owner.

## Approval checkpoint

Checkpoint: PR sequence (required by preset claude.heavy; per-PR approval also on). Self-check before review:

| Check | Result |
| --- | --- |
| Graph acyclic (each PR depends only on lower numbers) | pass |
| One area per PR; no mixed-area PR | pass |
| Ordering justified, exceptions listed | pass (10 exceptions above) |
| Infrastructure covers local and hosted config | pass (PR-01, PR-18, PR-19, PR-20 each state both) |
| Every packet has every required field, ≤ 1,500 words | pass (largest 1,453 words) |
| Every glossary row with a surface owned exactly once (44 rows) | pass with exception 5 (two split rows) |
| Every requirement and durable doc covered exactly once | pass |
| PR DAG available | pass (Skema render exit 0, no warnings) |

Numbered approval actions:

1. **Approve the sequence and packets v1.** Consequence: Create the project skeleton with checks and bundled Maps (PR-01) becomes ready for its per-PR approval.
2. **Approve exceptions 1–10.** Consequence: builders follow them. Rejecting one changes the affected packets through realignment.
3. **Approve the symbol-level split of the Robot and Scoreboard rows (exception 5)** or ask for a glossary realignment first. Consequence: a realignment re-versions the glossary and PR-04, PR-11 and PR-15 packets.
4. **Answer Q-demo-host** when ready. Consequence: PR-20 is unblocked.

Allowed decisions: `approved`, `changes-requested`, `rejected`. An approval that changes a contract, path, owner or dependency is recorded as `changes-requested`.

## Open questions

- Q-demo-host: Demo Server provider, domain, who pays (blocks PR-20).
- Q-name: project name; placeholder `xpilot-arcade` until answered (affects PR-01 and PR-18 artifact names only).
- Who performs the timed self-host run for README check 2.
