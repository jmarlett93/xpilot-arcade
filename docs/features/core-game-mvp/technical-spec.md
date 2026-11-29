# Technical spec: Core game MVP

Status: planned

This is the technical contract for the approved PRD
([`product/prds/core-game-mvp.md`](../../../product/prds/core-game-mvp.md) @ 032b18a, v4).
It turns every PRD behavior into a named requirement that a build can verify. Nothing in
it exists yet: the repository holds only product documents (git ls-files @ c2671d1).

The plan is deliberately small: one TypeScript package, one Node process that serves the
browser client, the WebSocket play channel, and the Health Check on one port, a plain
TypeScript browser client drawing on a Canvas, and GitHub Releases for artifacts. Each
technical choice is listed as an assumption (A-6 to A-22) for the pre-build Ponytail
review, and the items that change what a Player or Host sees are numbered decisions for
the human.

PRD requirement IDs (`FR-join`, …) are product IDs, not frontier items (alias
`prd-fr-ids`); this spec cites them as "PRD FR-…". Frontier items use the PRD review's
names and `FR-` IDs.

## Terms

Rows from the [feature glossary](glossary.md) this spec uses. All are `new`; there are no
existing rows (greenfield).

- Actors: Player, Host.
- Game: Game Server, Match, Dogfight, Ship, Robot, Classic Map (alias Map), Item,
  Respawn, Scoreboard, Score, Kill, Death.
- Joining: Game URL, Join, Leave, Display Name, Join Token, Verification Key, Room ID,
  Player Limit, Reconnect Grace, Resume Key.
- Wire: Game Message, Protocol Version, Join Request, Join Refusal, Player Input,
  Snapshot.
- Host hooks and operations: Game Server Options, Robot Target, Results Webhook,
  Results Delivery, Results Interval, Delivery Retry, Health Check, Game Server Log.
- Client: Control Binding, Settings Panel, Source Link.
- Delivery: Release Artifact, Demo Server.

Added by planning: Game Server Options, Room ID, Game Message, Protocol Version, Join
Request, Join Refusal, Player Input, Snapshot, Resume Key.

## Behaviors

### Actors

- **Player**: a person in a desktop browser with keyboard and mouse.
- **Host**: a person or platform that runs the Game Server; optionally issues Join Tokens,
  receives Results Deliveries, and polls the Health Check.
- **Game Server**: the authority for the Match. The browser client only shows what the
  Game Server sends and sends Player Input.

### Start (Host)

- Trigger: the Host runs `npx <release tarball URL> --map <name>` (A-13), or
  `npm start -- --map <name>` from a checkout.
- Loading: the Game Server reads the Classic Map before it listens; nothing is served
  until the Map has loaded.
- Success: one line naming the Map and the Game URL to share, then play is open.
- Failure: a Map that does not exist or does not parse stops startup with exit code 1 and
  one error naming the file; a bad option stops startup naming the option.

### Join (Player)

- Trigger: the Player opens the Game URL.
- Loading: the client bundle loads, then the name entry appears. With a Join Token in the
  URL fragment, the name entry is prefilled from the token's `name` and stays editable
  (D-003).
- Success: Join sends a Join Request; the Game Server answers `welcome`, spawns the Ship
  at a base, and streams Snapshots. The Player is flying.
- Failures, each shown as text on the name-entry screen with focus moved to it:
  "Not admitted" (missing, invalid or expired Join Token when a Verification Key is set),
  "Server full" (Player Limit reached), an invalid Display Name, and "Please reload: this
  page is out of date" (Protocol Version mismatch). The Player can correct the name and
  retry; the others need a new token, a free slot, or a reload.
- Empty case: with no other Players, Robots fill the Match to the Robot Target, so a
  Player never lands in an empty Map unless the Host set the Robot Target to 0.

### Play

- Ships thrust, turn, fire, and use shields; Map gravity, walls, shots and explosions act
  on them. Every Ship can damage every other Ship (Dogfight).
- When a Ship is destroyed, its pilot gets a Death; another Ship that caused it gets a
  Kill; Scores follow classic XPilot scoring (D-004). The Scoreboard updates within one
  second. The destroyed Ship respawns after the classic delay and keeps its Score.
- Items appear according to the Map's item options; picking one up changes the Ship as
  in classic XPilot, for the Item set in Decision 2.
- Score, fuel, shield and the destroyed/respawning state appear as text beside the
  canvas.

### Leave, drop, and reconnect

- Leave removes the Player and their Ship at once; a Robot may take the freed slot.
- A dropped connection starts the 15-second Reconnect Grace: the Ship leaves the world,
  the Score and the Player Limit slot are held (D-002). Reloading the page in the same tab
  within 15 seconds resumes the Player, who respawns with the same Score. After 15 seconds
  the Player is removed; joining again starts at zero.
- The client shows "Reconnecting…" while it retries, and "Disconnected" with a Join
  button after the grace.

### Results (Host)

- With a Results Webhook set, the Game Server POSTs a Results Delivery every Results
  Interval (default 60 s) and once on shutdown, with cumulative totals for every present
  Player and every departed Player not yet in a successful delivery. Robots are not
  included (D-004).
- Retry: a failure is retried 3 times with backoff (1 s, 2 s, 4 s); then the delivery is
  dropped and the Game Server Log shows one error naming the webhook and the failure. The
  Match is never paused or slowed by deliveries.

### Operations (Host)

- `GET /healthz` answers while the Game Server runs.
- The Game Server keeps no personal data beyond Display Names in memory for the Match,
  writes no files, and never logs Join Tokens or Display Names.

## Scope and constraints

In scope: everything in the PRD's In scope list, as specified below.

Out of scope (PRD and decisions): team, ball, treasure and race modes; spectators;
gamepad, touch and mobile; arcade rule changes; accounts and cross-Match rankings; any
private hosted-product logic or branding; CI parity against the reference server (D-1.3,
D-2.1); map or ship editors; metaserver listing. Also out for this MVP, as planning
non-goals: sound, custom ship shapes (every Ship uses the classic default hull), client
prediction (A-8), npm registry and container image publishing (A-13), signed Results
Deliveries (A-10), and an ADR directory.

Constraints:

- GPL-2.0-or-later for all code and assets; upstream credits kept; bundled Classic Maps and
  `robots.txt` are copied byte-for-byte from XPilot Infinity 5.4.0 with their notices
  (product/CURRENT_PRODUCT_STATE.md, Licensing).
- The Game Server is its own process; Hosts control it only over the network (Join Token,
  Results Webhook, Health Check, command-line options).
- Deployed builds come only from tagged releases; the client links to its exact source.
- Reference implementation: XPilot Infinity 5.4.0 (https://github.com/kekyo/xpilot-infinity,
  tag 5.4.0, accessed 2026-11-28). Physics need not match it exactly (D-2.1).
- Package and artifact names use the placeholder `xpilot-arcade` until Q-name is answered.

## Requirement index

| Display name | ID | Type | Owner |
| --- | --- | --- | --- |
| Classic Map model | `MODEL-classic-map` | MODEL | backend |
| Ship model | `MODEL-ship` | MODEL | backend |
| Match model | `MODEL-match` | MODEL | backend |
| Game Server Options contract | `CONTRACT-game-server-options` | CONTRACT | backend |
| Game Message protocol | `CONTRACT-game-message` | CONTRACT | backend |
| Join Token contract | `CONTRACT-join-token` | CONTRACT | backend |
| Results Delivery contract | `CONTRACT-results-delivery` | CONTRACT | backend |
| Health Check contract | `CONTRACT-health-check` | CONTRACT | backend |
| Player connection lifecycle | `STATE-player-connection` | STATE | backend |
| Results outbox | `STATE-results-outbox` | STATE | backend |
| Client screen flow | `STATE-client-screen` | STATE | frontend |
| Remembered Control Bindings | `STATE-control-bindings` | STATE | frontend |
| Start the Game Server with one command | `BEHAVIOR-start-game-server` | BEHAVIOR | backend |
| Simulate Ship flight | `BEHAVIOR-simulate-ship-flight` | BEHAVIOR | backend |
| Resolve Dogfight Kills and Respawns | `BEHAVIOR-resolve-dogfight-kills` | BEHAVIOR | backend |
| Top up the Match with Robots | `BEHAVIOR-top-up-robots` | BEHAVIOR | backend |
| Spawn and apply Items | `BEHAVIOR-spawn-and-apply-items` | BEHAVIOR | backend |
| Admit or refuse a Join | `BEHAVIOR-admit-players` | BEHAVIOR | backend |
| Render the Match view | `BEHAVIOR-render-match-view` | BEHAVIOR | frontend |
| Send Player Input from keys and mouse | `BEHAVIOR-send-player-input` | BEHAVIOR | frontend |
| Make menus keyboard and screen-reader accessible | `BEHAVIOR-make-menus-accessible` | BEHAVIOR | frontend |
| Show the Source Link | `BEHAVIOR-show-source-link` | BEHAVIOR | frontend |
| Build and check every change | `BEHAVIOR-build-and-check-project` | BEHAVIOR | infrastructure |
| Publish Release Artifacts from a tag | `BEHAVIOR-publish-tagged-release` | BEHAVIOR | infrastructure |
| Document self-hosting in the README | `BEHAVIOR-document-self-hosting` | BEHAVIOR | infrastructure |
| Run the Demo Server | `BEHAVIOR-run-demo-server` | BEHAVIOR | infrastructure |

Counts: 3 MODEL, 5 CONTRACT, 4 STATE, 14 BEHAVIOR; 17 backend, 5 frontend, 4
infrastructure.

## Requirements

Every "Today:" line below rests on the same evidence: the repository has no source,
build, or CI files (git ls-files @ c2671d1; discovery-index v1; CURRENT_PRODUCT_STATE
"Current capabilities: None").

### Classic Map model (`MODEL-classic-map`)

- Meaning: the Game Server's in-memory form of a bundled Classic Map: walls, bases, fuel
  stations, gravity and edge-wrap options, item options, and the map's name and size.
- Today: no map loader exists (observed, see above).
- After: every bundled Classic Map file loads unchanged into one `ClassicMap`, and a file
  that fails to load raises an error naming it.
- Type: MODEL
- Owner: backend
- Frontier: Bundled map play (`FR-bundled-map-play`), Map load error (`FR-map-load-error`)
- Terms: Classic Map, Item, Robot Target, Dogfight
- Inputs/outputs: input is a path to a `.xp` (legacy block grid), `.xp2` (XML polygon) or
  `.xpd` (gzip container holding an `.xp2`) file; output is `ClassicMap { name, width,
  height, edgeWrap, gravity, walls (polygons), bases, fuelStations, decor, itemOptions,
  skipped: string[] }`. The bundled set is the 12 files that XPilot Infinity 5.4.0
  installs (`lib/maps/Makefile.am` `xpilotmap_DATA`, observed 2026-11-28): blood-music,
  circle2, dodgers-robots, dodgers-legacy, dragon-1.0, ndh, ndh-1.3 (`.xpd`), polybloods,
  sadistic_bastard_v2, spaceball, teamcup (`.xp`), tourmination. They are copied into
  `maps/` byte-for-byte; `--map` takes the file's base name.
- Invariants and failures: map files are never modified. Map objects outside the MVP
  (cannons, wormholes, balls, ball areas and targets, treasures; Decision 1) are listed
  in `skipped` and logged once as `map.object-skipped`; decor is drawn without
  collision. Team options (`teamplay`, `teamimmunity`, team bases) are ignored because
  the mode is Dogfight (A-20). The map's own robot options are ignored; the Robot Target
  governs (A-19). A missing file, unreadable file, or parse error throws
  `ClassicMapLoadError` whose message names the file and, where known, the line.
- Depends on: `BEHAVIOR-build-and-check-project`
- Acceptance checks:
  1. `node --test` loads each of the 12 bundled files and asserts at least one base, a
     non-empty wall set, and the expected `name` from the file's `mapname` option.
  2. A truncated copy of `ndh.xp2` and a missing name each raise `ClassicMapLoadError`
     whose message contains the file path.
  3. `sha256sum maps/*` equals the hashes of the upstream 5.4.0 files listed in
     `maps/SOURCES.md`.
- Evidence: test names and pass results; hash comparison output.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Classic Map" model facet; `maps/SOURCES.md`
  (new: upstream path, tag, hash, license per file).
- Domain drafts: none
- Non-goals: non-bundled map files are not promised to load (they may work); map editing.

### Ship model (`MODEL-ship`)

- Meaning: the state of one Ship in the simulation: who flies it, where it is, and what
  it carries.
- Today: none (observed).
- After: one `Ship` type holds position, velocity, heading, fuel, shield, carried Items,
  and a life state of `flying`, `destroyed`, or `held`.
- Type: MODEL
- Owner: backend
- Frontier: Ship flight (`FR-ship-flight`), Respawn (`FR-respawn`), Item pickup
  (`FR-item-pickup`), Reconnect grace (`FR-reconnect-grace`)
- Terms: Ship, Player, Robot, Item, Respawn, Reconnect Grace
- Inputs/outputs: `Ship { id, pilot: { kind: "player", playerId } | { kind: "robot",
  robotId }, x, y, vx, vy, heading, fuel, shieldOn, items: Record<ItemKind, number>,
  life: "flying" | "destroyed" | "held", respawnAtTick? }`.
- Invariants and failures: only `flying` Ships collide, are drawn, or appear in other
  Players' Snapshots; a `held` Ship keeps no position (D-002) and respawns at a base on
  resume; fuel never goes below 0 or above tank capacity; item counts stay within the
  classic maximums.
- Depends on: `MODEL-classic-map`
- Acceptance checks: unit tests assert each invariant: a `held` or `destroyed` Ship is
  absent from `buildSnapshot` output for other Players; fuel clamps at 0 and at capacity.
- Evidence: test names and results.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Ship" model facet.
- Domain drafts: none
- Non-goals: custom ship shapes.

### Match model (`MODEL-match`)

- Meaning: the one continuous Match a Game Server runs, with its Players, Robots, Ships
  and Scoreboard.
- Today: none (observed).
- After: one `Match` per process holds every Player (present or held), every Robot, the
  Ships, the tick count, and Scoreboard entries, and enforces the Player Limit and Robot
  Target counts.
- Type: MODEL
- Owner: backend
- Frontier: Free-for-all scoring (`FR-ffa-scoring`), Robot top-up (`FR-robot-top-up`),
  Player limit (`FR-player-limit`), Minimal player data (`FR-minimal-player-data`)
- Terms: Match, Player, Robot, Ship, Scoreboard, Score, Kill, Death, Display Name, Robot
  Target, Player Limit, Join Token
- Inputs/outputs: `Match { tick, map: ClassicMap, players: Map<playerId, Player>,
  robots: Robot[], ships: Ship[] }`; `Player { playerId (server-generated join ID),
  tokenSubject?: string, displayName, kills, deaths, score, connection: "present" |
  "held" }`; `ScoreboardEntry { id, name, robot: boolean, kills, deaths, score }`.
- Invariants and failures: `players.size ≤ playerLimit`, counting held Players (D-002);
  `robots.length = max(0, robotTarget − players.size)` after each tick (D-001, A-18);
  a Display Name and token subject are the only Player data held and are dropped when the
  Player leaves the results outbox; Robots appear on the Scoreboard and never in Results
  Deliveries (D-004).
- Depends on: `MODEL-ship`
- Acceptance checks: unit tests: adding a Player at the limit throws `PlayerLimitReached`;
  after adding and removing Players the Robot count equals `max(0, target − players)`;
  `Player` has no fields beyond those listed (type-level test).
- Evidence: test names and results.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Match" and "Scoreboard" model facets.
- Domain drafts: none
- Non-goals: several Matches per process; persistence across restarts.

### Game Server Options contract (`CONTRACT-game-server-options`)

- Meaning: the command-line options a Host starts the Game Server with.
- Today: none (observed).
- After: `xpilot-arcade --map <name> [options]` parses and validates every option before
  anything starts, with defaults documented in the README.
- Type: CONTRACT
- Owner: backend
- Frontier: One-command start (`FR-server-start-command`), Robot top-up
  (`FR-robot-top-up`), Player limit (`FR-player-limit`), Join Token admission
  (`FR-token-admission`), Results delivery (`FR-results-delivery`)
- Terms: Game Server Options, Classic Map, Robot Target, Player Limit, Verification Key,
  Room ID, Results Webhook, Results Interval
- Inputs/outputs:

  | Option | Default | Meaning |
  | --- | --- | --- |
  | `--map <name>` | required | bundled Classic Map base name, or a path to a map file |
  | `--port <n>` | 8080 | HTTP, WebSocket and Health Check port |
  | `--robot-target <n>` | 8 | total Ships Robots fill to (A-12) |
  | `--player-limit <n>` | 16 | maximum Players, including held ones (A-12) |
  | `--verification-key <path>` | off | Ed25519 public key (PEM); turns Join Token checks on |
  | `--room-id <id>` | none | required when `--verification-key` is set; tokens must name it |
  | `--results-webhook <url>` | off | http(s) URL for Results Deliveries |
  | `--results-interval <s>` | 60 | seconds between deliveries, minimum 5 |

  `--help` prints this table. Parsing uses `node:util` `parseArgs` (no dependency).
- Invariants and failures: an unknown option, a bad number, an unreadable key, a
  non-http(s) webhook, or `--verification-key` without `--room-id` exits 1 with one error
  naming the option.
- Depends on: `BEHAVIOR-build-and-check-project`
- Acceptance checks: unit tests of `parseGameServerOptions` for every default and each
  failure above; `xpilot-arcade --help` output lists all eight options.
- Evidence: test results; captured `--help` output.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Game Server Options" contract facet; README
  options table (owned by `BEHAVIOR-document-self-hosting`).
- Domain drafts: none
- Non-goals: environment-variable or config-file equivalents.

### Game Message protocol (`CONTRACT-game-message`)

- Meaning: the JSON messages the browser client and the Game Server exchange over one
  WebSocket.
- Today: none (observed).
- After: the client connects to `/play` on the Game URL's host and port and exchanges
  the Game Messages below, all typed in `src/protocol/game-message.ts` and shared by both
  sides.
- Type: CONTRACT
- Owner: backend
- Frontier: Name entry and Join (`FR-name-entry-join`), Ship flight (`FR-ship-flight`),
  Free-for-all scoring (`FR-ffa-scoring`), Explicit leave (`FR-explicit-leave`),
  Reconnect grace (`FR-reconnect-grace`), Text game state (`FR-text-state`)
- Terms: Game Message, Protocol Version, Join Request, Join Refusal, Player Input,
  Snapshot, Resume Key, Display Name, Join Token, Leave, Scoreboard, Classic Map
- Inputs/outputs:
  - Client to server: Join Request `{ type: "join", protocol, name, token?, resumeKey? }`;
    Player Input `{ type: "input", seq, controls }` where `controls` is a bit set of held
    controls (turn left, turn right, thrust, fire, shield, and the Item controls of
    Decision 2) plus an optional `turn` from the mouse; `{ type: "leave" }`.
  - Server to client: `{ type: "welcome", protocol, shipId, resumeKey, map, tickRate }`
    where `map` is the geometry the client draws; Join Refusal `{ type: "refused",
    reason, message }`; Snapshot `{ type: "snapshot", tick, self: { fuel, shieldOn,
    items, life, respawnInMs? }, ships, shots, items, explosions }` with only objects in
    the Player's view; `{ type: "scoreboard", entries }` sent on change, at most once per
    500 ms.
  - Transport: WebSocket via the `ws` package on the same HTTP server (A-7); JSON text
    frames (A-7); Snapshots at 30 Hz from a 60 Hz simulation (A-8).
- Invariants and failures: the first client message must be a Join Request; anything
  else, or malformed JSON, closes the socket with code 1008. A different `protocol`
  number gets Join Refusal `protocol-mismatch`. Player Input before `welcome` is ignored.
- Depends on: `MODEL-match`
- Acceptance checks: a Node test client (global `WebSocket`) joins a test Game Server,
  receives `welcome` then a Snapshot within 1 s, sends `leave`, and the socket closes;
  a bad first message gets close code 1008; a wrong `protocol` gets `protocol-mismatch`.
- Evidence: integration test results.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Game Message protocol" contract facet.
- Domain drafts: none
- Non-goals: binary encoding, delta compression, client prediction (A-8).

### Join Token contract (`CONTRACT-join-token`)

- Meaning: the format a Host's platform uses to issue Join Tokens and the checks the Game
  Server applies.
- Today: none (observed).
- After: with a Verification Key set, a Join Token is a compact JWS (JWT) signed with
  Ed25519 (`alg: "EdDSA"`), carrying exactly `room`, `sub`, `name`, `exp`, and the Game
  Server accepts it only when the signature, `room`, and `exp` all check out.
- Type: CONTRACT
- Owner: backend
- Frontier: Join Token admission (`FR-token-admission`), Minimal player data
  (`FR-minimal-player-data`)
- Terms: Join Token, Verification Key, Room ID, Display Name, Game URL
- Inputs/outputs: input is the token string from the Join Request; output is
  `JoinTokenClaims { room, sub, name, exp }` or a rejection. The platform passes the token
  in the Game URL fragment (`https://host/#token=<jwt>`) so it is never sent in an HTTP
  request line or Referer (A-9). Verification uses `node:crypto` `verify` with the
  Ed25519 public key; no JWT library (A-9).
- Invariants and failures: reject when the header `alg` is not `EdDSA`, the signature
  fails, `room` differs from `--room-id`, `exp` is past (30 s clock-skew allowance), or a
  claim is missing. Every rejection yields Join Refusal `not-admitted`; the reason goes to
  the Game Server Log as `join.refused reason=<code>` without the token. Extra claims are
  ignored and never stored. `sub` is the player identifier kept for Results Deliveries;
  `name` only prefills the name entry (D-003).
- Depends on: `CONTRACT-game-server-options`
- Acceptance checks: unit tests with a test key pair: valid token accepted; missing,
  wrong-signature, wrong-room, expired, and `alg: none` tokens rejected; a log capture
  shows no token text.
- Evidence: test results.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Join Token" contract facet; README section
  "Join Tokens" with a 10-line Node example that signs a token.
- Domain drafts: none
- Non-goals: other algorithms (RS256, ES256), key rotation, JWKS fetching.

### Results Delivery contract (`CONTRACT-results-delivery`)

- Meaning: the HTTP request the Game Server sends to the Results Webhook.
- Today: none (observed).
- After: each Results Delivery is one `POST` with `Content-Type: application/json` and
  the body below; any 2xx response is success.
- Type: CONTRACT
- Owner: backend
- Frontier: Results delivery (`FR-results-delivery`), Minimal player data
  (`FR-minimal-player-data`)
- Terms: Results Delivery, Results Webhook, Room ID, Display Name, Join Token, Kill,
  Death, Score, Player
- Inputs/outputs:

  ```json
  {
    "room": "room-42",
    "map": "ndh",
    "sequence": 7,
    "sentAt": "2026-11-28T21:00:00Z",
    "reason": "interval",
    "players": [
      { "joinId": "j_3f9c", "playerId": "user-17", "name": "Ava",
        "kills": 4, "deaths": 2, "score": 31, "present": true }
    ]
  }
  ```

  `room` is null without `--room-id`; `reason` is `interval` or `shutdown`; `playerId` is
  the Join Token `sub`, or null without tokens; `joinId` is a random per-Join identifier
  so two Players with the same name stay distinct (A-22); `present` is false for a
  departed Player. `sequence` increases by one per delivery, including dropped ones.
- Invariants and failures: totals are cumulative for the Join; Robots never appear; no
  other personal data appears. A non-2xx status, network error, or 5-second timeout is a
  failure handled by `STATE-results-outbox`.
- Depends on: `MODEL-match`, `CONTRACT-join-token`
- Acceptance checks: a schema test asserts the exact key set of the body and of each
  player; a test with a Robot in the Match asserts it is absent.
- Evidence: test results.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Results Delivery" contract facet; README
  section "Results Webhook".
- Domain drafts: none
- Non-goals: request signing (A-10), per-kill events.

### Health Check contract (`CONTRACT-health-check`)

- Meaning: the status endpoint a Host's orchestrator polls.
- Today: none (observed).
- After: `GET /healthz` returns `200` with `{ status: "ok", version, sourceUrl, map,
  players, robots, playerLimit, uptimeSeconds }` whenever the Game Server is running.
- Type: CONTRACT
- Owner: backend
- Frontier: Health check (`FR-health-check`)
- Terms: Health Check, Game Server, Classic Map, Player Limit, Source Link
- Inputs/outputs: as above; other methods get `405`.
- Invariants and failures: the Game Server listens only after the Map loads, so any
  answer means ready; after a shutdown signal it answers `503` with `status: "stopping"`
  until exit. No personal data in the body.
- Depends on: `BEHAVIOR-start-game-server`
- Acceptance checks: integration test: `GET /healthz` is 200 with the listed keys in under
  100 ms; `POST` is 405; during shutdown it is 503.
- Evidence: test results.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Health Check" contract facet; README.
- Domain drafts: none
- Non-goals: metrics endpoints.

### Player connection lifecycle (`STATE-player-connection`)

- Meaning: the server-side states of one Player from Join to removal, including the
  Reconnect Grace.
- Today: none (observed).
- After: each Player is `present`, `held`, or removed; a drop holds the Player for 15
  seconds, a Join Request with the right Resume Key resumes them, Leave or expiry removes
  them.
- Type: STATE
- Owner: backend
- Frontier: Reconnect grace (`FR-reconnect-grace`), Explicit leave (`FR-explicit-leave`),
  Name entry and Join (`FR-name-entry-join`)
- Terms: Player, Ship, Reconnect Grace, Resume Key, Leave, Join, Player Limit, Score,
  Respawn, Robot Target
- Inputs/outputs: on `welcome` the Game Server issues a 128-bit random Resume Key. Socket
  close without `leave` sets `held`: the Ship becomes `held` (out of the world), Score and
  Player Limit slot stay (D-002). A Join Request carrying a held Player's Resume Key within
  15 s resumes that Player and respawns the Ship at a base; the Join Token is not
  re-checked on resume. `leave` removes the Player at once. Expiry removes the Player at
  15 s. A removed Player passes to `STATE-results-outbox` as departed.
- Invariants and failures: an unknown or expired Resume Key is treated as a fresh Join
  (new Player, zero Score). A Resume Key for a `present` Player (second tab) is ignored
  and treated as a fresh Join (A-11). A reconnect within the grace is not a departure
  (PRF-006).
- Depends on: `MODEL-match`, `CONTRACT-game-message`
- Acceptance checks: integration tests with a fake clock: drop and resume at 14 s keeps
  Ship ID and Score and the Ship is absent from others' Snapshots meanwhile; drop and
  rejoin at 16 s starts at Score 0 with a new `joinId`; `leave` removes the Player from the
  next Scoreboard message.
- Evidence: test results.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Player connection lifecycle" diagram.
- Domain drafts: none
- Non-goals: resuming in another browser or device.

### Results outbox (`STATE-results-outbox`)

- Meaning: what the Game Server keeps to make Results Deliveries correct across failures,
  and how it sends, retries, and logs them.
- Today: none (observed).
- After: with a Results Webhook set, one delivery runs at a time at each Results Interval
  and on shutdown; departed Players stay in deliveries until one that contains them
  succeeds; failures retry 3 times and then log one error.
- Type: STATE
- Owner: backend
- Frontier: Results delivery (`FR-results-delivery`), Delivery retry and log
  (`FR-results-retry-log`)
- Terms: Results Webhook, Results Delivery, Results Interval, Delivery Retry, Game Server
  Log, Player
- Inputs/outputs: state is `{ departed: Player[], inFlight: boolean, sequence }`. On each
  interval tick, if no delivery is in flight, build one from present Players plus
  `departed`. Attempt, then retry after 1 s, 2 s, 4 s (A-10). Each failed attempt logs
  `results.retry webhook=<url> attempt=<n> error=<status or message>` (WARN); after the
  third retry fails, log `results.dropped webhook=<url> sequence=<n> error=<…>` (ERROR)
  once. On success remove from `departed` exactly the Players that delivery contained.
  On SIGINT or SIGTERM: stop admitting Joins, wait for any in-flight delivery, send a
  `shutdown` delivery with the same retry policy, then exit 0.
- Invariants and failures: deliveries never run concurrently; an interval tick during an
  in-flight delivery is skipped; webhook calls never block the simulation loop; the
  webhook URL's query string is redacted in logs.
- Depends on: `CONTRACT-results-delivery`, `STATE-player-connection`
- Acceptance checks (fake clock and a local HTTP stub):
  1. Interval 60 s: deliveries arrive at 60 s and 120 s; SIGTERM sends one with `reason:
     "shutdown"` and the process exits 0.
  2. `--results-interval 10` delivers every 10 s.
  3. Webhook returning 500: the log shows 3 `results.retry` lines then one
     `results.dropped` line for that sequence.
  4. A Player who leaves during the outage appears with `present: false` in the first
     delivery after recovery, with correct totals, and not in the one after.
- Evidence: test results with captured log lines.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Results Delivery" flow diagram.
- Domain drafts: none
- Non-goals: persisting the outbox to disk.

### Client screen flow (`STATE-client-screen`)

- Meaning: the browser client's screens and the transitions between them.
- Today: none (observed).
- After: the client moves between name entry, joining, playing, refused, reconnecting, and
  disconnected screens, driven only by Game Messages and socket events.
- Type: STATE
- Owner: frontend
- Frontier: Name entry and Join (`FR-name-entry-join`), Join Token admission
  (`FR-token-admission`), Player limit (`FR-player-limit`), Reconnect grace
  (`FR-reconnect-grace`), Explicit leave (`FR-explicit-leave`)
- Terms: Join, Join Request, Join Refusal, Display Name, Join Token, Resume Key, Leave,
  Game URL, Protocol Version
- Inputs/outputs:
  - Name entry: shown on load; prefilled from the token's `name` claim (decoded, not
    verified, in the client) when `#token=` is present; Join sends a Join Request.
  - Joining: "Joining…" until `welcome` or Join Refusal.
  - Playing: canvas and text state; a Leave button and `Escape` menu send `leave`.
  - Refused: the refusal text on the name-entry screen ("Not admitted", "Server full",
    the name rule, "Please reload: this page is out of date").
  - Reconnecting: on unexpected socket close, retry every 2 s for up to 15 s with the
    Resume Key from sessionStorage (A-11). Reloading the tab also resumes.
  - Disconnected: after 15 s, "Disconnected" with a Join button that starts fresh.
- Invariants and failures: the Resume Key is cleared on `leave` and on the Disconnected
  screen; the token is read from the fragment and the fragment is then removed from the
  address bar with `history.replaceState`.
- Depends on: `CONTRACT-game-message`
- Acceptance checks (Playwright against a local Game Server):
  1. Open the URL, type a name, press Enter: a Snapshot is drawn; with the network
     profile in Decision 4, page load to interactive name entry is under 5 s and Join to
     first drawn Snapshot is under 2 s (proposed check for AC-join-30s, PRF-007).
  2. With a token in the fragment, the name field shows the token's name and is
     editable.
  3. Refusals show the four texts; "Server full" appears when the limit is reached.
  4. Reload within 15 s resumes with the same Score; after 16 s, Disconnected.
- Evidence: Playwright report.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Player connection lifecycle" diagram (client
  screens are labeled on it).
- Domain drafts: none
- Non-goals: lobby, server browser.

### Remembered Control Bindings (`STATE-control-bindings`)

- Meaning: the per-browser record of which key drives each control, edited in the Settings
  Panel.
- Today: none (observed).
- After: every control can be rebound in the Settings Panel, which also shows the controls
  reference; bindings persist in localStorage and default to the classic XPilot keys.
- Type: STATE
- Owner: frontend
- Frontier: Control rebinding (`FR-control-rebinding`)
- Terms: Control Binding, Settings Panel
- Inputs/outputs: `ControlBinding { control: Control, key: string (KeyboardEvent.code) }`
  stored as JSON under `controlBindings.v1`. Defaults are the XPilot Infinity 5.4.0 client
  defaults (fact F-2), for example turn left `KeyA`, turn right `KeyS`, thrust
  `ShiftLeft`, fire `Enter`, shield `Space`. "Reset to defaults" restores them.
- Invariants and failures: one key per control; binding a key already in use swaps the two
  controls and says so; unreadable or missing storage falls back to defaults without an
  error.
- Depends on: `BEHAVIOR-send-player-input`
- Acceptance checks: Playwright: rebind thrust to `KeyW`, reload, hold `KeyW`, and the
  Player Input sent has the thrust bit set (AC-rebind); the Settings Panel lists every
  control with its key.
- Evidence: Playwright report.
- Architecture impact: none
- Durable docs/ADRs: none
- Domain drafts: none
- Non-goals: gamepad, per-account sync.

### Start the Game Server with one command (`BEHAVIOR-start-game-server`)

- Meaning: one command loads the Map, opens one port for the client, WebSocket and Health
  Check, and prints the Game URL.
- Today: none (observed).
- After: `xpilot-arcade --map <name>` prints `Game Server running <map name> — share
  http://<host>:<port>/` within 5 seconds, or exits 1 with an error naming the Map file.
- Type: BEHAVIOR
- Owner: backend
- Frontier: One-command start (`FR-server-start-command`), Map load error
  (`FR-map-load-error`), Bundled map play (`FR-bundled-map-play`), Minimal player data
  (`FR-minimal-player-data`)
- Terms: Game Server, Game URL, Classic Map, Game Server Options, Game Server Log, Health
  Check
- Inputs/outputs: one `node:http` server serves the built client from `dist/client/`,
  `GET /healthz`, and the WebSocket upgrade at `/play`. The Game URL uses the first
  non-internal IPv4 address (or `localhost` when none) and the port. The Game Server Log
  is plain lines on stdout (INFO) and stderr (WARN, ERROR): `<ISO time> <LEVEL> <event>
  key=value…` (A-15). Events: `server.started`, `map.object-skipped`,
  `map.load-failed`, `join.admitted`, `join.refused`, `player.removed`, `results.retry`,
  `results.dropped`, `match.tick-lag`, `server.stopping`.
- Invariants and failures: no file writes; Display Names and Join Tokens never appear in
  the log (joins log `joinId`).
- Depends on: `MODEL-classic-map`, `CONTRACT-game-server-options`
- Acceptance checks: a test spawns the built binary for each of the 12 bundled Maps,
  waits for `server.started`, joins with the test client, receives a Snapshot with at
  least one Ship, and stops it (AC-maps-load, AC-start-one-command); a broken map file
  makes the process exit 1 with stderr containing its path; a log capture over a join and
  leave contains no Display Name.
- Evidence: test results with captured output.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Today → After" and context diagram.
- Domain drafts: none
- Non-goals: HTTPS termination inside the Game Server (Hosts and the Demo Server put a
  proxy in front).

### Simulate Ship flight (`BEHAVIOR-simulate-ship-flight`)

- Meaning: the fixed-tick physics that moves Ships, shots and explosions on the Map.
- Today: none (observed).
- After: at 60 ticks per second, Ships thrust and turn from Player Input, Map gravity and
  walls act on them, shots fly and hit, and explosions push and damage nearby Ships, using
  constants ported from XPilot Infinity 5.4.0 defaults.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Ship flight (`FR-ship-flight`)
- Terms: Ship, Classic Map, Player Input, Match
- Inputs/outputs: `stepMatch(match, inputs)` is pure and deterministic for the same inputs
  and seed. Tick rate 60 Hz follows Infinity's `framesPerSecond` default (observed:
  `src/server/cmdline.c` line 2045 @ 5.4.0). Wall contact follows the Map's
  `allowplayercrashes` and bounce options.
- Invariants and failures: the simulation loop never awaits I/O; once a minute the Game
  Server Log records how far the loop fell behind wall-clock time as `match.tick-lag
  max_ms=<n>`, which the desync check reads.
- Depends on: `MODEL-ship`, `MODEL-classic-map`
- Acceptance checks (proposed for PRF-005): unit tests: thrust raises speed along the
  heading and burns fuel; turning changes heading at the configured rate; with Map
  gravity a coasting Ship accelerates toward it; a Ship flying into a wall crashes or
  bounces per the Map option; a shot that reaches a Ship hits it; an explosion within its
  radius damages a Ship; with edge wrap a Ship leaving one edge enters the opposite one;
  two runs with the same inputs and seed produce identical states after 600 ticks.
- Evidence: test results.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Ship" model facet.
- Domain drafts: none
- Non-goals: parity with the reference server (D-1.3, D-2.1).

### Resolve Dogfight Kills and Respawns (`BEHAVIOR-resolve-dogfight-kills`)

- Meaning: who scored when a Ship is destroyed, and how the Ship comes back.
- Today: none (observed).
- After: any Ship can damage any other; each destruction gives its pilot a Death, gives a
  Kill to the other Ship that caused it, updates Scores by classic XPilot scoring, and the
  Ship respawns at a base after the classic delay with its Score kept.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Free-for-all scoring (`FR-ffa-scoring`), Respawn (`FR-respawn`)
- Terms: Dogfight, Ship, Kill, Death, Score, Scoreboard, Respawn, Robot
- Inputs/outputs: `resolveDogfightHits` emits `{ victim, killer? }`; `recordKill`,
  `recordDeath`, `scoreKill` update entries; the `scoreboard` Game Message goes out
  within 500 ms.
- Invariants and failures: a wall crash or self-inflicted destruction is a Death with no
  Kill (D-004, A-21); a Robot's kill counts as a Death for the Player (D-004); team
  immunity never applies (A-20); the Score formula follows Infinity's scoring code (fact
  F-1). Spawn picks a free base, or the least recently used base when all are occupied
  (fact F-4).
- Depends on: `BEHAVIOR-simulate-ship-flight`, `MODEL-match`
- Acceptance checks: unit tests: Ship A destroys Ship B, A's Kills and B's Deaths go up
  by one and Scores move per the formula; a wall crash adds a Death only; a destroyed Ship
  is `flying` again after the respawn delay with the same Score; integration: two test
  clients see the Scoreboard change within 1 s of the kill (AC-dogfight-score).
- Evidence: test results.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Scoreboard" model facet.
- Domain drafts: none
- Non-goals: limited lives, rounds.

### Top up the Match with Robots (`BEHAVIOR-top-up-robots`)

- Meaning: Robots fill the Match to the Robot Target, leave as Players join, and come
  back as Players leave, and they fly and fight.
- Today: none (observed).
- After: with Robot Target N and P Players (present or held), the Match holds max(0,
  N − P) Robots within one tick of any change, and each Robot flies, avoids walls, and
  attacks the nearest Ship using a port of the classic default robot.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Robot top-up (`FR-robot-top-up`)
- Terms: Robot, Robot Target, Match, Ship, Scoreboard, Player
- Inputs/outputs: `topUpRobots(match, robotTarget)`; Robot names come from the bundled
  `robots.txt` (copied unchanged from 5.4.0). A Robot that leaves is removed from the
  Scoreboard.
- Invariants and failures: the newest Robot leaves first; Robots never count against the
  Player Limit; a Robot Target of 0 means no Robots.
- Depends on: `MODEL-match`, `BEHAVIOR-simulate-ship-flight`
- Acceptance checks: unit test: target 4, 0 Players gives 4 Robots; 1 Player joins gives
  3 Robots and 4 Ships (AC-robots-fill); that Player is held, still 3; Player removed,
  back to 4; a 600-tick run of 4 Robots on `ndh` ends with at least one Kill recorded and
  no Robot stuck in one place for the whole run.
- Evidence: test results.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Match" model facet.
- Domain drafts: none
- Non-goals: robot difficulty settings, external robot controllers, suibots.

### Spawn and apply Items (`BEHAVIOR-spawn-and-apply-items`)

- Meaning: Items appear according to the Map's item options, and a Ship that touches one
  gains its classic effect.
- Today: none (observed).
- After: the Game Server spawns the MVP Item kinds (Decision 2) at the rates the Map's
  item probability options give, and a pickup applies the classic effect to the Ship.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Item pickup (`FR-item-pickup`)
- Terms: Item, Ship, Classic Map, Snapshot
- Inputs/outputs: `spawnItems(match)` per tick from `itemOptions`; `pickUpItem(ship,
  item)` on contact. Kinds outside the MVP set never spawn and are logged once in
  `map.object-skipped`.
- Invariants and failures: item counts stay within classic maximums; a Map with
  `itemprobmult` 0 (for example `dodgers-robots`) spawns no Items.
- Depends on: `MODEL-ship`, `BEHAVIOR-simulate-ship-flight`
- Acceptance checks (proposed for PRF-005): per MVP kind, a unit test that pickup changes
  the Ship as specified (fuel rises to at most capacity; wide angle adds side shots; rear
  shot adds a rear shot; afterburner raises thrust power; and so on per Decision 2); a
  10 000-tick run on `ndh` spawns at least one Item; the same run on `dodgers-robots`
  spawns none.
- Evidence: test results.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Ship" model facet.
- Domain drafts: none
- Non-goals: Item kinds outside Decision 2.

### Admit or refuse a Join (`BEHAVIOR-admit-players`)

- Meaning: the Game Server's checks on a Join Request, in a fixed order.
- Today: none (observed).
- After: a Join Request is checked for Protocol Version, Resume Key, Display Name, Join
  Token (when a Verification Key is set), and Player Limit, in that order, and is either
  admitted with `welcome` or refused with one Join Refusal reason.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Name entry and Join (`FR-name-entry-join`), Join Token admission
  (`FR-token-admission`), Player limit (`FR-player-limit`), Minimal player data
  (`FR-minimal-player-data`)
- Terms: Join, Join Request, Join Refusal, Protocol Version, Resume Key, Display Name, Join
  Token, Verification Key, Player Limit, Player, Ship
- Inputs/outputs: Display Name rule (A-12): trimmed, 1 to 16 characters, no control
  characters; duplicates allowed. Admission adds the Player to the Match, spawns the Ship,
  and sends `welcome`; refusal sends Join Refusal and closes the socket.
- Invariants and failures: a matching Resume Key skips the token and limit checks (the
  slot is already held); a refused join never changes the Match.
- Depends on: `CONTRACT-join-token`, `STATE-player-connection`, `MODEL-match`
- Acceptance checks: integration tests: with a key set, missing, invalid, and expired
  tokens get `not-admitted` (AC-token-refused); at the limit, `server-full`
  (AC-server-full); a held Player's slot counts toward the limit; a 17-character name gets
  `invalid-name`; a valid join receives `welcome` and a Snapshot.
- Evidence: test results.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Join" flow diagram.
- Domain drafts: none
- Non-goals: bans, rate limiting.

### Render the Match view (`BEHAVIOR-render-match-view`)

- Meaning: what the Player sees while playing: the Map, Ships, shots, Items, the
  Scoreboard, and essential state as text.
- Today: none (observed).
- After: the client draws Snapshots on a Canvas 2D view centered on the Player's Ship,
  interpolating about 100 ms behind the newest Snapshot, shows the Scoreboard, and shows
  Score, fuel, shield, and destroyed/respawning state as text, with no rapid full-screen
  flashing.
- Type: BEHAVIOR
- Owner: frontend
- Frontier: Text game state (`FR-text-state`), No rapid flashing (`FR-no-rapid-flash`),
  Free-for-all scoring (`FR-ffa-scoring`), Ship flight (`FR-ship-flight`)
- Terms: Snapshot, Scoreboard, Score, Ship, Item, Classic Map, Respawn, Kill, Death
- Inputs/outputs: inputs are `welcome.map`, Snapshots, and `scoreboard` messages. The text
  state is a DOM region with `aria-live="polite"` that updates at most twice a second
  (for example "Score 31 · Fuel 72% · Shield off" and "Destroyed — respawning in 3 s").
- Invariants and failures: explosions and hits are drawn locally around the object, never
  as a full-canvas flash; no effect changes more than a quarter of the canvas's mean
  brightness more than three times in any second (WCAG 2.3.1); a Snapshot gap over 500 ms
  shows "Connection unstable" text.
- Depends on: `CONTRACT-game-message`
- Acceptance checks (proposed for PRF-005): Playwright reads the text-state region after
  scripted fire, death and respawn and finds the Score, fuel, shield and respawn texts; a
  frame-sampling test during a scripted explosion records mean canvas luminance at 60 Hz
  and finds no more than 3 changes over 10% within any 1-second window; the Scoreboard
  lists Robots and Players with Kills, Deaths, Score.
- Evidence: Playwright report.
- Architecture impact: update
- Durable docs/ADRs: none
- Domain drafts: none
- Non-goals: WebGL, sound, textures from `textures/*.ppm`.

### Send Player Input from keys and mouse (`BEHAVIOR-send-player-input`)

- Meaning: turning held keys and mouse movement into Player Input.
- Today: none (observed).
- After: while playing, the client sends Player Input whenever the held controls change
  and at least every 100 ms, using the Control Bindings; with pointer lock, mouse
  movement turns the Ship and the left button fires.
- Type: BEHAVIOR
- Owner: frontend
- Frontier: Ship flight (`FR-ship-flight`), Control rebinding (`FR-control-rebinding`)
- Terms: Player Input, Control Binding, Ship
- Inputs/outputs: `KeyboardEvent.code` mapped through Control Bindings; `controls` bit
  set and `turn` per `CONTRACT-game-message`.
- Invariants and failures: keys are released when the window loses focus; game keys do
  nothing while a menu or text field has focus.
- Depends on: `CONTRACT-game-message`
- Acceptance checks: unit test of the key-to-controls mapping; Playwright: holding the
  thrust key sends `controls` with the thrust bit and blur sends all-released.
- Evidence: test results.
- Architecture impact: none
- Durable docs/ADRs: none
- Domain drafts: none
- Non-goals: gamepad, touch.

### Make menus keyboard and screen-reader accessible (`BEHAVIOR-make-menus-accessible`)

- Meaning: everything outside the game canvas is usable by keyboard and screen reader and
  meets WCAG 2.2 AA contrast.
- Today: none (observed).
- After: name entry, refusal and status messages, the Leave menu, and the Settings Panel
  are native HTML controls with labels, visible focus, and AA contrast; status changes are
  announced.
- Type: BEHAVIOR
- Owner: frontend
- Frontier: Accessible menus and screens (`FR-accessible-ui`)
- Terms: Settings Panel, Join Refusal, Display Name, Leave
- Inputs/outputs: HTML `form`, `label`, `button`, `dialog`; refusals in a `role="alert"`
  region.
- Invariants and failures: no keyboard trap; `Escape` closes dialogs.
- Depends on: `STATE-client-screen`, `STATE-control-bindings`
- Acceptance checks (proposed for PRF-005): `@axe-core/playwright` with tags `wcag2a`,
  `wcag2aa`, `wcag22aa` reports zero violations on name entry, each refusal, the Leave
  menu, and the Settings Panel; a keyboard-only Playwright run (Tab, Enter, Escape) joins,
  opens the Settings Panel, rebinds a control, and leaves.
- Evidence: Playwright report.
- Architecture impact: none
- Durable docs/ADRs: none
- Domain drafts: none
- Non-goals: an accessible version of the canvas game itself.

### Show the Source Link (`BEHAVIOR-show-source-link`)

- Meaning: the client links to the exact source and license of the release it runs.
- Today: none (observed).
- After: the name-entry screen and the Settings Panel show "Source (GPL-2.0-or-later)"
  linking to the release tag's source and a "License" link to the GPL text.
- Type: BEHAVIOR
- Owner: frontend
- Frontier: Client source link (`FR-client-source-link`)
- Terms: Source Link, Release Artifact, Settings Panel
- Inputs/outputs: `SourceInfo { version, sourceUrl }` injected at build time (esbuild
  `define`) from `package.json` `version` and the repository URL:
  `<repo>/tree/v<version>`; a development build links to `<repo>/tree/<commit>`.
- Invariants and failures: a release build without a tag fails the build rather than
  linking to the wrong source.
- Depends on: `BEHAVIOR-publish-tagged-release`
- Acceptance checks: in the release workflow, the built client contains
  `tree/v<version>` matching the tag; Playwright finds both links on name entry
  (AC-source-link).
- Evidence: workflow log; Playwright report.
- Architecture impact: none
- Durable docs/ADRs: none
- Domain drafts: none
- Non-goals: none.

### Build and check every change (`BEHAVIOR-build-and-check-project`)

- Meaning: the project skeleton and the checks every pull request must pass.
- Today: no package manifest, build, or CI (observed).
- After: one `package.json` (Node 24 LTS, ESM, placeholder name `xpilot-arcade`, `bin`
  entry) with `npm run build` (tsc for server code, esbuild for the client bundle),
  `npm run check` (type-check plus `node --test`), `npm run e2e` (Playwright), and a
  GitHub Actions workflow running them on every pull request.
- Type: BEHAVIOR
- Owner: infrastructure
- Frontier: Tagged release artifacts (`FR-tagged-release`) (enabling: every acceptance
  check above runs through it)
- Terms: Game Server, Release Artifact
- Inputs/outputs: runtime dependency `ws`; dev dependencies `typescript`, `esbuild`,
  `@types/node`, `@types/ws`, `@playwright/test`, `@axe-core/playwright` (A-6, A-14).
- Invariants and failures: `package-lock.json` committed; `npm ci` on a clean clone
  succeeds; the GPL notice and upstream credits stay in the README and `LICENSE`.
- Depends on: none
- Acceptance checks: the pull-request workflow runs build, check and e2e and passes on
  the skeleton with one trivial test.
- Evidence: workflow run link.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Release and hosting topology" diagram.
- Domain drafts: none
- Non-goals: monorepo tooling, linters beyond `tsc`.

### Publish Release Artifacts from a tag (`BEHAVIOR-publish-tagged-release`)

- Meaning: pushing a version tag publishes the Game Server artifact and the browser client
  bundle, each pointing to its exact source.
- Today: no release process (observed).
- After: pushing `v<version>` runs the release workflow, which checks that the tag equals
  `package.json` `version`, runs all checks, and attaches `xpilot-arcade-<version>.tgz`
  (`npm pack`: Game Server, built client, bundled Maps, `robots.txt`, licenses) and
  `xpilot-arcade-client-<version>.zip` (the client bundle alone) to a GitHub Release
  whose notes link to the tag's source.
- Type: BEHAVIOR
- Owner: infrastructure
- Frontier: Tagged release artifacts (`FR-tagged-release`)
- Terms: Release Artifact, Game Server, Source Link
- Inputs/outputs: workflow `.github/workflows/release.yml`, permission `contents: write`
  only.
- Invariants and failures: a tag that does not match `version`, or any failing check,
  publishes nothing.
- Depends on: `BEHAVIOR-build-and-check-project`
- Acceptance checks: a `v0.0.1-rc.1` tag produces a release with both files; `npx
  <tgz URL> --map ndh` on a runner with only Node 24 prints the Game URL (fact F-7).
- Evidence: release URL; workflow log.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Release and hosting topology" diagram.
- Domain drafts: none
- Non-goals: npm registry publishing and container images until Q-name (A-13).

### Document self-hosting in the README (`BEHAVIOR-document-self-hosting`)

- Meaning: the README tells a new Host how to start, choose a Map, and use Join Tokens and
  the Results Webhook.
- Today: the README describes the project and says "Status: planning" (observed:
  README.md).
- After: the README has a "Run a Game Server" section (install Node 24, the one command,
  the Game URL), the Map list, the options table with defaults, "Join Tokens" (format and
  a signing example), "Results Webhook" (payload and retry), "Health Check", and credits.
- Type: BEHAVIOR
- Owner: infrastructure
- Frontier: README self-host (`FR-readme-self-host`), One-command start
  (`FR-server-start-command`)
- Terms: Host, Game Server, Classic Map, Game Server Options, Join Token, Results
  Webhook, Results Delivery, Health Check, Game URL
- Inputs/outputs: README.md only.
- Invariants and failures: every option and default in the README matches `--help`
  (checked by a test that compares them).
- Depends on: `BEHAVIOR-publish-tagged-release`, `CONTRACT-game-server-options`,
  `CONTRACT-join-token`, `CONTRACT-results-delivery`, `CONTRACT-health-check`
- Acceptance checks: the README/`--help` consistency test passes; a person who has not
  seen the repository follows only the README on a clean machine and is playing in
  their own browser in under 10 minutes, timed and recorded (AC-selfhost-10min,
  AC-start-one-command).
- Evidence: test result; timed run record.
- Architecture impact: none
- Durable docs/ADRs: README.md
- Domain drafts: none
- Non-goals: hosting guides for specific providers.

### Run the Demo Server (`BEHAVIOR-run-demo-server`)

- Meaning: a public Game Server running a tagged release, and the load check that proves
  it holds 8 Players plus Robots for 30 minutes.
- Today: no hosted service (observed: CURRENT_PRODUCT_STATE).
- After: a public HTTPS address serves a tagged release behind a TLS proxy, and the
  scripted load check passes against it.
- Type: BEHAVIOR
- Owner: infrastructure
- Frontier: Public Demo Server (`FR-demo-server`)
- Terms: Demo Server, Game Server, Release Artifact, Player, Robot, Snapshot, Scoreboard,
  Health Check
- Inputs/outputs: `deploy/demo-server/` holds the proxy config and service unit for the
  host chosen in Decision 5; `scripts/load-check.ts` connects 8 scripted Players with the
  global `WebSocket`, sends random Player Input, and reports pass or fail.
- Invariants and failures: the Demo Server runs only Release Artifacts; the Health Check
  is monitored.
- Depends on: `BEHAVIOR-publish-tagged-release`, `CONTRACT-health-check`
- Acceptance checks (proposed for PRF-007, Decision 3): over 30 minutes with 8 scripted
  Players and Robot Target 12: (a) the logged `match.tick-lag` never exceeds 100 ms;
  (b) no scripted Player goes more than 500 ms without a Snapshot except during a
  deliberate drop; (c) no unplanned disconnects; (d) every 60 s each Player's last
  `scoreboard` matches the Game Server's within 1 s; (e) mean downstream per Player stays
  under 1 Mbit/s (A-8). Also a person plays from the public address for 5 minutes
  (AC-demo-load).
- Evidence: load-check report; Health Check probe log; release tag running.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Release and hosting topology" diagram;
  `deploy/demo-server/README.md`.
- Domain drafts: none
- Non-goals: autoscaling, several rooms.

## Dependency graph

Arrows read "depends on". No cycles.

- `BEHAVIOR-build-and-check-project` → none
- `MODEL-classic-map`, `CONTRACT-game-server-options` → build
- `MODEL-ship` → `MODEL-classic-map`
- `MODEL-match` → `MODEL-ship`
- `BEHAVIOR-simulate-ship-flight` → `MODEL-ship`, `MODEL-classic-map`
- `BEHAVIOR-resolve-dogfight-kills` → `BEHAVIOR-simulate-ship-flight`, `MODEL-match`
- `BEHAVIOR-top-up-robots` → `MODEL-match`, `BEHAVIOR-simulate-ship-flight`
- `BEHAVIOR-spawn-and-apply-items` → `MODEL-ship`, `BEHAVIOR-simulate-ship-flight`
- `CONTRACT-game-message` → `MODEL-match`
- `CONTRACT-join-token` → `CONTRACT-game-server-options`
- `CONTRACT-results-delivery` → `MODEL-match`, `CONTRACT-join-token`
- `STATE-player-connection` → `MODEL-match`, `CONTRACT-game-message`
- `STATE-results-outbox` → `CONTRACT-results-delivery`, `STATE-player-connection`
- `BEHAVIOR-start-game-server` → `MODEL-classic-map`, `CONTRACT-game-server-options`
- `CONTRACT-health-check` → `BEHAVIOR-start-game-server`
- `BEHAVIOR-admit-players` → `CONTRACT-join-token`, `STATE-player-connection`, `MODEL-match`
- `STATE-client-screen`, `BEHAVIOR-render-match-view`, `BEHAVIOR-send-player-input` →
  `CONTRACT-game-message`
- `STATE-control-bindings` → `BEHAVIOR-send-player-input`
- `BEHAVIOR-make-menus-accessible` → `STATE-client-screen`, `STATE-control-bindings`
- `BEHAVIOR-publish-tagged-release` → build
- `BEHAVIOR-show-source-link` → `BEHAVIOR-publish-tagged-release`
- `BEHAVIOR-document-self-hosting` → release and the four Host-facing contracts
- `BEHAVIOR-run-demo-server` → `BEHAVIOR-publish-tagged-release`, `CONTRACT-health-check`

## Cross-area contracts

| Contract | Producer | Consumer | Shared surface |
| --- | --- | --- | --- |
| Game Message protocol (`CONTRACT-game-message`) | backend | frontend | `src/protocol/game-message.ts`, `src/protocol/display-name.ts` |
| Source Link build constants (`BEHAVIOR-show-source-link`) | infrastructure | frontend | `SourceInfo` injected by the build |
| Release Artifact contents (`BEHAVIOR-publish-tagged-release`) | infrastructure | Hosts, Demo Server | `npm pack` tarball, client zip |
| Join Token (`CONTRACT-join-token`) | Host platform | backend | JWT claims `room`, `sub`, `name`, `exp` |
| Results Delivery (`CONTRACT-results-delivery`) | backend | Host platform | POST JSON body |
| Health Check (`CONTRACT-health-check`) | backend | Host orchestrator, Demo Server monitor | `GET /healthz` |

The frontend may not change `src/protocol/`; the backend owns it, and a protocol change
bumps the Protocol Version.

## Facts to verify before build

| ID | Fact | Status | Owner | Checkpoint |
| --- | --- | --- | --- | --- |
| F-1 | Classic XPilot score formula (kill transfer, crash penalty) as implemented in XPilot Infinity 5.4.0 `src/server/` scoring code | unknown | backend | before building `BEHAVIOR-resolve-dogfight-kills` |
| F-2 | XPilot Infinity 5.4.0 client default keys for every MVP control (`src/client/event.c`, `doc/man/xpilot-infinity-sdl.man`) | unknown | frontend | before building `STATE-control-bindings` |
| F-3 | `.xpd` container layout: header `XPD <n>`, then name/size records with the `.xp2` first (observed only for `ndh-1.3.xpd` header, 2026-11-28) | assumed | backend | before building `MODEL-classic-map` |
| F-4 | How Infinity spawns Ships when Ships outnumber bases (sharing vs refusing) | unknown | backend | before building `BEHAVIOR-resolve-dogfight-kills` |
| F-5 | Ship, shot, gravity, and item constants ported from Infinity defaults give playable flight at 60 Hz | assumed | backend | `BEHAVIOR-simulate-ship-flight` acceptance |
| F-6 | Node 24 LTS runs `node --test` on `.ts` files via type stripping, and `ws` supports it | assumed | infrastructure | `BEHAVIOR-build-and-check-project` |
| F-7 | `npx <GitHub release tarball URL> --map ndh` runs the `bin` on a machine with only Node 24 | assumed | infrastructure | `BEHAVIOR-publish-tagged-release` acceptance |
| F-8 | JSON Snapshots culled to the view stay under 1 Mbit/s per Player with 8 Players and Robots | assumed | backend | `BEHAVIOR-run-demo-server` load check |
| F-9 | The repository can run GitHub Actions and create Releases (public repo jmarlett93/xpilot-arcade) | assumed | infrastructure | `BEHAVIOR-build-and-check-project` |
| F-10 | The default robot behavior in `robotdef.c` can be ported in reduced form without the rest of the server | assumed | backend | before building `BEHAVIOR-top-up-robots` |

Observed facts used (no verification needed): the 12 installed Maps and their three
formats (`lib/maps/Makefile.am` @ 5.4.0); object types per Map (element tags in each
`.xp2`, 2026-11-28); 21 Item kinds (`src/common/item.h` @ 5.4.0); `framesPerSecond`
default 60 (`src/server/cmdline.c` line 2045 @ 5.4.0). All accessed via the GitHub API on
2026-11-28.

## Architecture documentation plan

The published [architecture overview](architecture-overview.md) is the durable
architecture document. No ADR directory exists or is proposed; decisions live in this
spec and the overview. Model and contract facets are headed so PR notes can link to them.

### Diagram plan

Skema 0.3.3 is recorded in run tools, so every diagram is a Skema Manifest under
[`diagrams/`](diagrams/) with its SVG rendered beside it and embedded in the overview.

- Game Server context
  - Purpose: show the new system boundary: browser client, Game Server, Map files, and the
    Host's optional token issuer, Results Webhook, and orchestrator.
  - Type: flowchart (context)
  - Home: architecture-overview.md "Context"; `diagrams/game-server-context.json`
  - Source requirements: `BEHAVIOR-start-game-server`, `CONTRACT-game-message`,
    `CONTRACT-join-token`, `CONTRACT-results-delivery`, `CONTRACT-health-check`
  - Convention and validation: Skema; `skema render` exit 0, no warnings.
- Match domain model
  - Purpose: relationships among Match, Classic Map, Ship, Player, Robot, Item,
    Scoreboard, Results Delivery.
  - Type: flowchart (domain model)
  - Home: architecture-overview.md "Models"; `diagrams/match-domain-model.json`
  - Source requirements: `MODEL-classic-map`, `MODEL-ship`, `MODEL-match`,
    `CONTRACT-results-delivery`
  - Convention and validation: as above.
- Join flow
  - Purpose: the multi-step Join from Game URL to Snapshots, with refusal.
  - Type: sequenceDiagram (drawn as an ordered Skema flow)
  - Home: architecture-overview.md "Join flow"; `diagrams/join-flow.json`
  - Source requirements: `BEHAVIOR-admit-players`, `CONTRACT-game-message`,
    `STATE-client-screen`
  - Convention and validation: as above.
- Results Delivery flow
  - Purpose: interval, POST, retry with backoff, drop and log.
  - Type: sequenceDiagram (drawn as an ordered Skema flow)
  - Home: architecture-overview.md "Results Delivery flow";
    `diagrams/results-delivery-flow.json`
  - Source requirements: `STATE-results-outbox`, `CONTRACT-results-delivery`
  - Convention and validation: as above.
- Player connection lifecycle
  - Purpose: server and client states from name entry to removal, including the
    Reconnect Grace.
  - Type: stateDiagram-v2 (drawn as Skema states)
  - Home: architecture-overview.md "Player connection lifecycle";
    `diagrams/player-connection-states.json`
  - Source requirements: `STATE-player-connection`, `STATE-client-screen`
  - Convention and validation: as above.
- Release and hosting topology
  - Purpose: tag to release workflow to GitHub Release to a Host machine and the Demo
    Server.
  - Type: flowchart (deployment)
  - Home: architecture-overview.md "Release and hosting";
    `diagrams/release-and-hosting-topology.json`
  - Source requirements: `BEHAVIOR-build-and-check-project`,
    `BEHAVIOR-publish-tagged-release`, `BEHAVIOR-run-demo-server`
  - Convention and validation: as above.

PR dependency DAG: belongs to `sequence.md` at sequencing, not here.

## Migration and rollout

Greenfield: no data, users, or deployed versions to migrate. Rollout is the first tagged
release, then the Demo Server on that tag. The first tag waits for Q-name only if the
human wants final artifact names before any public release; otherwise it ships with the
placeholder name and a rename is a later alias change.

## Local and hosted configuration

- Local: Node 24 LTS; `npm ci`; `npm run build`; `npm start -- --map ndh`; Playwright
  browsers via `npx playwright install chromium` for `npm run e2e`.
- Hosted, GitHub: Actions enabled; the release workflow needs `contents: write`.
- Hosted, Demo Server: a host, DNS name, and TLS certificate (Decision 5); the proxy
  forwards HTTP and WebSocket upgrades to the Game Server port; a process supervisor
  restarts it; Health Check monitoring.
- No secrets in the repository. A Host's Verification Key is a public key file they
  provide.

## Coverage matrix

### Frontier to requirements

| Frontier item | Requirements |
| --- | --- |
| One-command start (`FR-server-start-command`) | `BEHAVIOR-start-game-server`, `CONTRACT-game-server-options`, `BEHAVIOR-document-self-hosting` |
| Bundled map play (`FR-bundled-map-play`) | `MODEL-classic-map`, `BEHAVIOR-start-game-server` |
| Map load error (`FR-map-load-error`) | `MODEL-classic-map`, `BEHAVIOR-start-game-server` |
| Name entry and Join (`FR-name-entry-join`) | `STATE-client-screen`, `BEHAVIOR-admit-players`, `CONTRACT-game-message`, `STATE-player-connection` |
| Ship flight (`FR-ship-flight`) | `BEHAVIOR-simulate-ship-flight`, `MODEL-ship`, `CONTRACT-game-message`, `BEHAVIOR-send-player-input`, `BEHAVIOR-render-match-view` |
| Free-for-all scoring (`FR-ffa-scoring`) | `BEHAVIOR-resolve-dogfight-kills`, `MODEL-match`, `CONTRACT-game-message`, `BEHAVIOR-render-match-view` |
| Respawn (`FR-respawn`) | `BEHAVIOR-resolve-dogfight-kills`, `MODEL-ship` |
| Robot top-up (`FR-robot-top-up`) | `BEHAVIOR-top-up-robots`, `MODEL-match`, `CONTRACT-game-server-options` |
| Item pickup (`FR-item-pickup`) | `BEHAVIOR-spawn-and-apply-items`, `MODEL-ship` |
| Player limit (`FR-player-limit`) | `BEHAVIOR-admit-players`, `MODEL-match`, `CONTRACT-game-server-options`, `STATE-client-screen` |
| Explicit leave (`FR-explicit-leave`) | `STATE-player-connection`, `STATE-client-screen`, `CONTRACT-game-message` |
| Reconnect grace (`FR-reconnect-grace`) | `STATE-player-connection`, `STATE-client-screen`, `MODEL-ship`, `CONTRACT-game-message` |
| Join Token admission (`FR-token-admission`) | `CONTRACT-join-token`, `BEHAVIOR-admit-players`, `STATE-client-screen`, `CONTRACT-game-server-options` |
| Results delivery (`FR-results-delivery`) | `CONTRACT-results-delivery`, `STATE-results-outbox`, `CONTRACT-game-server-options` |
| Delivery retry and log (`FR-results-retry-log`) | `STATE-results-outbox` |
| Control rebinding (`FR-control-rebinding`) | `STATE-control-bindings`, `BEHAVIOR-send-player-input` |
| Accessible menus and screens (`FR-accessible-ui`) | `BEHAVIOR-make-menus-accessible` |
| Text game state (`FR-text-state`) | `BEHAVIOR-render-match-view`, `CONTRACT-game-message` |
| No rapid flashing (`FR-no-rapid-flash`) | `BEHAVIOR-render-match-view` |
| Minimal player data (`FR-minimal-player-data`) | `MODEL-match`, `CONTRACT-join-token`, `CONTRACT-results-delivery`, `BEHAVIOR-admit-players`, `BEHAVIOR-start-game-server` |
| Health check (`FR-health-check`) | `CONTRACT-health-check` |
| Tagged release artifacts (`FR-tagged-release`) | `BEHAVIOR-publish-tagged-release`, `BEHAVIOR-build-and-check-project` |
| Client source link (`FR-client-source-link`) | `BEHAVIOR-show-source-link` |
| README self-host (`FR-readme-self-host`) | `BEHAVIOR-document-self-hosting` |
| Public Demo Server (`FR-demo-server`) | `BEHAVIOR-run-demo-server` |

### Requirements to acceptance checks

| Requirement | Acceptance check (PRD criterion where one exists) |
| --- | --- |
| `MODEL-classic-map` | 12 bundled Maps load; broken and missing files raise errors naming the path; hashes match upstream (AC-maps-load) |
| `MODEL-ship` | held and destroyed Ships absent from others' Snapshots; fuel clamps |
| `MODEL-match` | Player Limit throws at limit; Robot count equals max(0, target − players); Player fields fixed |
| `CONTRACT-game-server-options` | defaults and each failure exit 1 naming the option; `--help` lists eight options |
| `CONTRACT-game-message` | join gets welcome and Snapshot within 1 s; bad first message closes 1008; protocol mismatch refused |
| `CONTRACT-join-token` | valid accepted; missing, bad signature, wrong room, expired, `alg: none` rejected; no token in logs |
| `CONTRACT-results-delivery` | exact key sets; Robots absent |
| `CONTRACT-health-check` | 200 with keys under 100 ms; 405 on POST; 503 while stopping |
| `STATE-player-connection` | resume at 14 s keeps Ship and Score; 16 s starts fresh; Leave removes at once (AC-reconnect) |
| `STATE-results-outbox` | interval and shutdown deliveries; custom interval; 3 retries then one drop line; departed Player delivered once after recovery (AC-results-sent, AC-webhook-retry) |
| `STATE-client-screen` | join under network profile timings; token prefill editable; four refusal texts; reload resume and Disconnected (AC-join-30s, AC-server-full, AC-token-refused, AC-reconnect) |
| `STATE-control-bindings` | rebind thrust, reload, thrust works (AC-rebind) |
| `BEHAVIOR-start-game-server` | each bundled Map starts and serves a Snapshot; broken map exits 1 naming it; no Display Name in logs (AC-start-one-command, AC-maps-load) |
| `BEHAVIOR-simulate-ship-flight` | thrust, turn, gravity, wall, shot, explosion, edge wrap, determinism tests |
| `BEHAVIOR-resolve-dogfight-kills` | Kill and Death counts, crash is Death only, respawn keeps Score, Scoreboard within 1 s (AC-dogfight-score) |
| `BEHAVIOR-top-up-robots` | 4 → 3 → 3 → 4 Robots; Robots score a Kill and move (AC-robots-fill) |
| `BEHAVIOR-spawn-and-apply-items` | per-kind pickup effects; spawn on `ndh`, none on `dodgers-robots` |
| `BEHAVIOR-admit-players` | not-admitted, server-full, held slot counts, invalid-name, valid join (AC-token-refused, AC-server-full) |
| `BEHAVIOR-render-match-view` | text-state contents; luminance flash test; Scoreboard contents |
| `BEHAVIOR-send-player-input` | mapping unit test; thrust bit and blur release |
| `BEHAVIOR-make-menus-accessible` | axe zero violations on four screens; keyboard-only run |
| `BEHAVIOR-show-source-link` | built client links to `tree/v<version>`; both links visible (AC-source-link) |
| `BEHAVIOR-build-and-check-project` | pull-request workflow passes build, check, e2e |
| `BEHAVIOR-publish-tagged-release` | rc tag produces both files; npx from tarball prints Game URL |
| `BEHAVIOR-document-self-hosting` | README matches `--help`; timed new-Host run under 10 minutes (AC-selfhost-10min) |
| `BEHAVIOR-run-demo-server` | 30-minute load check (a) to (e); 5-minute human play (AC-demo-load) |

## Numbered decisions and consequences

Technical choices made here, each an assumption for the pre-build Ponytail verdict. A-1
to A-5 belong to the PRD review; D-001 to D-004 are the human's.

| ID | Choice | Status | Owner | Consequence |
| --- | --- | --- | --- | --- |
| A-6 | One TypeScript package on Node 24 LTS; plain TypeScript browser client with Canvas 2D and DOM, no UI framework | assumed | backend | smallest stack the PRD needs; client UI stays a handful of screens |
| A-7 | WebSocket via `ws` on the same HTTP server and port; JSON text Game Messages | assumed | backend | one port to expose; easy to debug; larger than binary on the wire |
| A-8 | Server-authoritative 60 Hz simulation; 30 Hz Snapshots culled to the Player's view; client interpolation about 100 ms; no client prediction | assumed | backend | input feels one round trip late on distant connections; much less code |
| A-9 | Join Token is an EdDSA (Ed25519) JWT verified with `node:crypto`, claims `room`, `sub`, `name`, `exp`, passed in the URL fragment | assumed | backend | Host platforms need an Ed25519 key; no JWT dependency |
| A-10 | Results Delivery is a POST with `fetch`, 5 s timeout, backoff 1, 2, 4 s, serialized, unsigned | assumed | backend | Hosts must keep the webhook URL secret; signing can be added later |
| A-11 | Resume Key stored in sessionStorage: a reload in the same tab resumes; a new tab is a new Player | inferred (A-4 and D-002) | frontend | closing the tab and reopening it does not resume |
| A-12 | Defaults: Robot Target 8, Player Limit 16, port 8080; Display Name 1–16 characters, no control characters, duplicates allowed | assumed (A-3) | backend | documented in README; human reviews |
| A-13 | Release Artifacts are GitHub Release assets; the one command is `npx <tarball URL> --map <name>`; no npm or container publishing yet | assumed | infrastructure | no registry account or name needed before Q-name |
| A-14 | Tests use `node:test`, Playwright, and `@axe-core/playwright`; CI is GitHub Actions | assumed | infrastructure | three dev dependencies for browser checks |
| A-15 | Game Server Log is plain `time LEVEL event key=value` lines on stdout and stderr | assumed | backend | readable by a new Host and greppable by orchestrators |
| A-16 | Map objects outside the MVP are skipped with a warning (Decision 1) | assumed | human | see Decision 1 |
| A-17 | MVP Item set (Decision 2) | assumed | human | see Decision 2 |
| A-18 | Held Players count toward the Robot Target, so no Robot joins and leaves during a 15 s grace | inferred (D-001, D-002) | backend | slot stays reserved for the held Player |
| A-19 | A Map's own robot options are ignored; its item options are honored | inferred (PRD FR-robots, FR-items) | backend | the Host controls Robot count on every Map |
| A-20 | Team options in a Map are ignored; every bundled Map plays as Dogfight | inferred (D-1.4, PRD FR-dogfight) | backend | team maps play free-for-all |
| A-21 | A self-inflicted destruction is a Death with no Kill | inferred (D-004) | backend | matches classic scoring |
| A-22 | Results Deliveries carry a random per-Join `joinId` so same-named Players stay distinct | inferred (PRD Data section allows "Match stats") | backend | not personal data; Ponytail may cut it |

### Decisions for the human

1. **Map objects outside the MVP** (A-16). Bundled Maps contain cannons (circle2, ndh),
   wormholes (ndh, dragon-1.0), and ball or treasure objects (blood-music, polybloods,
   sadistic_bastard_v2, spaceball, dragon-1.0). Options: (a) skip them with a startup
   warning; the Maps still play as Dogfight but without cannon fire or wormhole travel;
   (b) also implement cannons and wormholes, about two more simulation features. Ball and
   treasure stay out either way (team modes are out of scope). Recommended: (a).
2. **MVP Item set** (A-17). Classic XPilot has 21 Item kinds (`src/common/item.h`).
   Options: (a) all 21; (b) the kinds that only change existing Ship systems or add shots:
   fuel, tank, wide angle, rear shot, afterburner, emergency thrust, emergency shield,
   armor; other kinds never spawn and are logged; (c) a different list. Recommended: (b);
   consequence: mines, missiles, lasers, cloak, and the rest are absent until a later PRD.
3. **What "no desync" means** (PRF-007, Q-desync-definition). Proposed: the five load
   checks (a) to (e) in `BEHAVIOR-run-demo-server`. Approve or change the thresholds.
4. **What "typical broadband" means** (PRF-007). Proposed: 25 Mbit/s down, 3 Mbit/s up,
   100 ms round trip, emulated in Playwright; pass is page load to name entry under 5 s
   and Join to first Snapshot under 2 s, leaving the rest of the 30 s for typing. Approve
   or change.
5. **Demo Server host** (Q-demo-host). Which provider, domain, and who pays. A single
   small VM with a TLS proxy is enough. Needed before `BEHAVIOR-run-demo-server` only.
6. **Proposed checks for PRD gaps** (PRF-005): physics, Items, Leave, Respawn, Health
   Check, accessibility, text state, flashing, and minimal data checks as written in the
   requirements above. Approve as acceptance for those PRD lines.

## Open questions

- **Q-name** (open, from the PRD): the project name. Blocks final Release Artifact and
  package names, not behavior; `xpilot-arcade` is the placeholder everywhere.
- **Q-demo-host** (new): Demo Server provider, domain, and owner (Decision 5).
- **Q-desync-definition** (from the PRD review): answered by Decision 3 once approved.
- **Q-webhook-signing** (new, non-blocking): should Results Deliveries be signed (for
  example an HMAC header with a Host secret)? Planned answer: no for the MVP (A-10).
