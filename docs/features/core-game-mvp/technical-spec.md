# Technical spec: Core game MVP

Status: planned

## Changed since v1

- Added: departed-Player cap of 256 with a Webhook and discard at removal without one, per D-005 (Results outbox, Match model, two acceptance checks).
- Added: refuelling at fuel stations, full fuel on Respawn, and the zero-fuel rule (Simulate Ship flight, Match model, three acceptance checks; assumption A-23).
- Added: checks on untrusted input: Display Names drawn only as text, a 4 KiB message size limit, a 10 s first-message timeout, and static files served only from inside `dist/client/` (Game Message protocol, Start the Game Server, Render the Match view; four acceptance checks).
- Added: shutdown bound: an in-flight delivery is aborted on shutdown, the worst case is 27 s, and a second signal exits at once with a `results.dropped` line (Results outbox; assumption A-26; one acceptance check).
- Added: duplicate Join Token `sub` allowed (Join Token contract, assumption A-24); least-recently-used base spawn as a design choice with a unit test (Resolve Dogfight Kills, assumption A-25).
- Added: Node 24 type-stripping rules (`erasableSyntaxOnly`, `rewriteRelativeImportExtensions`, compiled JS in the tarball) and a check that the built `dist/` runs the simulation tests (Build and check every change).
- Added: the time-boxed simulation spike for F-1, F-5, F-10; facts F-11 (Maps without any refuel) and F-12 (browser throttling does not reach WebSocket frames) (Facts to verify before build).
- Added: Rejected review findings section; decision request on Results identity without tokens (Q-results-identity) and on the meaning of "playable".
- Changed: Results Delivery player rows are `{ playerId, name, kills, deaths, score, present }`; `playerId` always means the Join Token `sub`; the internal Match key is `joinId` (Results outbox, Match model, Player connection lifecycle).
- Changed: Scoreboard entries are keyed by `shipId` and built from Players and Robots, which hold the only copy of the counts (Match model).
- Changed: Terms adds Welcome and Results Outbox (Terms).
- Changed: Snapshots carry every `flying` Ship, shot, explosion and Item, with integer positions, instead of only objects in the Player's view (Game Message protocol, assumption A-8).
- Changed: Items are exactly fuel, tank, wide angle, rear shot, afterburner, armor; no Item controls in Player Input (D-006; Spawn and apply Items, Game Message protocol).
- Changed: unsupported Map objects are ignored with one startup warning per kind (D-008; Classic Map model).
- Changed: Demo Server pass criteria are tick lag ≤ 100 ms, Snapshot gap ≤ 500 ms, no unplanned disconnects; bandwidth is reported, not judged (D-007; Run the Demo Server).
- Changed: the broadband Join check runs through a local delay proxy so WebSocket traffic sees the 100 ms round trip (Client screen flow check 1; decision request 1).
- Changed: one flashing threshold (no more than 3 luminance changes over 10% in any second), sampled in the page with `requestAnimationFrame` and a downsampled `getImageData` (Render the Match view).
- Changed: Robot check is a seeded 3,600-tick run with at least one Kill and every Robot moving, marked reduced-Robot acceptance (Top up the Match with Robots).
- Changed: Health Check body is `{ status, version }`; `--results-interval` accepts any positive integer; Join Token `exp` is checked without a clock-skew allowance; a development build shows "development build" instead of a commit link (Start the Game Server, Join Token contract, Show the Source Link).
- Changed: Show the Source Link depends on Build and check every change; the tag-mismatch failure and the built-client tag check move to Publish Release Artifacts from a tag.
- Changed: webhook URLs are logged as scheme, host and path only (Results outbox); the README states shutdown timing, the departed cap, the logged path, and same-name Players (Document self-hosting in the README).
- Changed: the requirement index carries each requirement's acceptance-check count and PRD criteria, replacing the second coverage table (Requirement index, Coverage matrix).
- Changed: human decision requests renumbered: v1 Decisions 1, 2, 3 are answered by D-008, D-006, D-007; v1 Decision 4 is request 1, Decision 6 is request 2, Decision 5 is request 3 (Decision requests for the human).
- Changed: diagram plan points at the merged requirement IDs; the release-and-hosting topology now shows the local checkout, the TLS proxy and the Demo Server's Game Server; player-connection-states marks where a removed Player goes; render and validate results recorded (Diagram plan).
- Removed: Ship model (`MODEL-ship`), merged into Match model (`MODEL-match`).
- Removed: Game Server Options contract (`CONTRACT-game-server-options`) and Health Check contract (`CONTRACT-health-check`), merged into Start the Game Server with one command (`BEHAVIOR-start-game-server`).
- Removed: Results Delivery contract (`CONTRACT-results-delivery`), merged into Results outbox (`STATE-results-outbox`).
- Removed: Remembered Control Bindings (`STATE-control-bindings`), merged into Send Player Input from keys and mouse (`BEHAVIOR-send-player-input`).
- Removed: `joinId` from the Results Delivery body and assumption A-22 (rejected by review) (Results outbox, Numbered decisions).
- Removed: Snapshot culling to the Player's view (Game Message protocol).
- Removed: fact F-4 (spawn when Ships outnumber bases); replaced by assumption A-25 (Facts to verify before build).
- Removed: acceptance check (d) "each Player's scoreboard matches the server's" and the 1 Mbit/s pass threshold (e) from the Demo Server load check (Run the Demo Server).
- Removed: Health Check fields `sourceUrl`, `map`, `players`, `robots`, `playerLimit`, `uptimeSeconds` and the "listed keys" check (Start the Game Server).
- Removed: the 30 s clock-skew allowance and the "minimum 5" on `--results-interval`.
- Removed: Item kinds emergency thrust and emergency shield and their controls (Spawn and apply Items).
- Removed: the 600-tick Robot Kill check and its AC-robots-fill attribution (Top up the Match with Robots).
- Removed: the "Requirements to acceptance checks" table, the arrow list under Dependency graph, and empty `Domain drafts`, `Non-goals: none` and repeated `Evidence` fields (Coverage matrix, Dependency graph, Requirements).

This is the technical contract for the approved PRD
([`product/prds/core-game-mvp.md`](../../../product/prds/core-game-mvp.md) @ 032b18a, v4).
Nothing in it exists yet: the repository holds only product documents (git ls-files @
c2671d1).

The plan is deliberately small: one TypeScript package, one Node process that serves the
browser client, the WebSocket play channel and the Health Check on one port, a plain
TypeScript Canvas client, and GitHub Releases for artifacts. PRD requirement IDs
(`FR-join`, …) are product IDs (alias `prd-fr-ids`) cited as "PRD FR-…"; frontier items
use the PRD review's names and `FR-` IDs.

## Terms

Rows from the [feature glossary](glossary.md); all are `new` (greenfield). Actors: Player,
Host. Game: Game Server, Match, Dogfight, Ship, Robot, Classic Map (alias Map), Item,
Respawn, Scoreboard, Score, Kill, Death. Joining: Game URL, Join, Leave, Display Name, Join
Token, Verification Key, Room ID, Player Limit, Reconnect Grace, Resume Key. Wire: Game
Message, Protocol Version, Join Request, Welcome, Join Refusal, Player Input, Snapshot.
Host hooks: Game Server Options, Robot Target, Results Webhook, Results Delivery, Results
Outbox, Results Interval, Delivery Retry, Health Check, Game Server Log. Client: Control
Binding, Settings Panel, Source Link. Delivery: Release Artifact, Demo Server.

## Behaviors

- **Actors.** Player: a person in a desktop browser with keyboard and mouse. Host: a person
  or platform that runs the Game Server and may issue Join Tokens, receive Results
  Deliveries, and poll the Health Check. Game Server: the only authority; the client shows
  what it sends and sends Player Input.
- **Start.** `npx --yes <release tarball URL> --map <name>` or `npm start -- --map <name>`.
  Nothing is served until the Map loads; success prints the Game URL; failure exits 1
  naming the file or option.
- **Join.** The Player opens the Game URL and types a Display Name (prefilled from a Join
  Token's `name`, editable, D-003). Success: `welcome`, a Ship at a base, Snapshots.
  Refusals appear as text on the name-entry screen with focus moved to them: "Not
  admitted", "Server full", the name rule, "Please reload: this page is out of date".
  With no other Players, Robots fill the Match to the Robot Target.
- **Play.** Ships thrust, turn, fire and shield under Map gravity and walls; every Ship can
  damage every other (Dogfight). A destruction is a Death for its pilot and a Kill for
  the other Ship that caused it, scored by classic XPilot scoring (D-004); the Scoreboard
  updates within a second; the Ship respawns with full fuel and its Score. Fuel stations
  refuel nearby Ships. The six Items (D-006) appear per the Map's item options. Score,
  fuel, shield and respawn state show as text beside the canvas.
- **Leave, drop, reconnect.** Leave removes the Player at once. A drop starts the
  15-second Reconnect Grace: the Ship leaves the world, Score and slot are held (D-002); a
  reload in the same tab resumes. The client shows "Reconnecting…", then "Disconnected"
  with a Join button.
- **Results.** With a Results Webhook, cumulative totals for Players (never Robots) go out
  every Results Interval and on shutdown, with retries, per Results outbox.
- **Operations.** `GET /healthz` answers while running. No files written; Display Names
  and Join Tokens never logged.

## Scope and constraints

In scope: the PRD's In scope list, as specified below.

Out of scope (PRD and decisions): team, ball, treasure and race modes; spectators;
gamepad, touch and mobile; arcade rule changes; accounts and rankings; private
hosted-product logic or branding; CI parity against the reference server (D-1.3, D-2.1);
map or ship editors; metaserver listing. Planning non-goals: sound, custom ship shapes,
client prediction, Snapshot culling (A-8), npm registry and container publishing (A-13),
signed Results Deliveries (A-10), rate limiting, and an ADR directory. Map objects other
than walls, bases, fuel stations, decor and item options are ignored (D-008).

Constraints:

- GPL-2.0-or-later for all code and assets; bundled Classic Maps and `robots.txt` are
  copied byte-for-byte from XPilot Infinity 5.4.0 with their notices.
- The Game Server is its own process; Hosts control it only over the network and with
  command-line options.
- Deployed builds come only from tagged releases; the client links to its exact source.
- Reference implementation: XPilot Infinity 5.4.0 (https://github.com/kekyo/xpilot-infinity,
  tag 5.4.0, accessed 2026-11-28). Physics need not match it (D-2.1).
- Package and artifact names use the placeholder `xpilot-arcade` until Q-name is answered.

## Requirement index

| Display name | ID | Type | Owner | Acceptance checks (PRD criteria) |
| --- | --- | --- | --- | --- |
| Classic Map model | `MODEL-classic-map` | MODEL | backend | 4 (AC-maps-load) |
| Match model | `MODEL-match` | MODEL | backend | 5 (none) |
| Game Message protocol | `CONTRACT-game-message` | CONTRACT | backend | 5 (none) |
| Join Token contract | `CONTRACT-join-token` | CONTRACT | backend | 3 (AC-token-refused) |
| Player connection lifecycle | `STATE-player-connection` | STATE | backend | 3 (AC-reconnect) |
| Results outbox | `STATE-results-outbox` | STATE | backend | 9 (AC-results-sent, AC-webhook-retry) |
| Client screen flow | `STATE-client-screen` | STATE | frontend | 4 (AC-join-30s, AC-server-full, AC-token-refused, AC-reconnect) |
| Start the Game Server with one command | `BEHAVIOR-start-game-server` | BEHAVIOR | backend | 6 (AC-start-one-command, AC-maps-load) |
| Simulate Ship flight | `BEHAVIOR-simulate-ship-flight` | BEHAVIOR | backend | 3 (none) |
| Resolve Dogfight Kills and Respawns | `BEHAVIOR-resolve-dogfight-kills` | BEHAVIOR | backend | 3 (AC-dogfight-score) |
| Top up the Match with Robots | `BEHAVIOR-top-up-robots` | BEHAVIOR | backend | 2 (AC-robots-fill) |
| Spawn and apply Items | `BEHAVIOR-spawn-and-apply-items` | BEHAVIOR | backend | 2 (none) |
| Admit or refuse a Join | `BEHAVIOR-admit-players` | BEHAVIOR | backend | 1 (AC-token-refused, AC-server-full) |
| Render the Match view | `BEHAVIOR-render-match-view` | BEHAVIOR | frontend | 4 (none) |
| Send Player Input from keys and mouse | `BEHAVIOR-send-player-input` | BEHAVIOR | frontend | 3 (AC-rebind) |
| Make menus keyboard and screen-reader accessible | `BEHAVIOR-make-menus-accessible` | BEHAVIOR | frontend | 2 (none) |
| Show the Source Link | `BEHAVIOR-show-source-link` | BEHAVIOR | frontend | 1 (AC-source-link) |
| Build and check every change | `BEHAVIOR-build-and-check-project` | BEHAVIOR | infrastructure | 2 (none) |
| Publish Release Artifacts from a tag | `BEHAVIOR-publish-tagged-release` | BEHAVIOR | infrastructure | 3 (AC-source-link) |
| Document self-hosting in the README | `BEHAVIOR-document-self-hosting` | BEHAVIOR | infrastructure | 2 (AC-selfhost-10min, AC-start-one-command) |
| Run the Demo Server | `BEHAVIOR-run-demo-server` | BEHAVIOR | infrastructure | 2 (AC-demo-load) |

Counts: 2 MODEL, 2 CONTRACT, 3 STATE, 14 BEHAVIOR; 12 backend, 5 frontend, 4
infrastructure; 21 requirements.

## Requirements

Every "Today:" line rests on the same evidence: the repository has no source, build, or
CI files (git ls-files @ c2671d1; discovery-index v1; CURRENT_PRODUCT_STATE "Current
capabilities: None"). Evidence for every requirement is the named test, Playwright, or
workflow output for each acceptance check unless a requirement says otherwise. Domain
drafts are none for every requirement and are omitted.

### Classic Map model (`MODEL-classic-map`)

- Meaning: the Game Server's in-memory form of a bundled Classic Map.
- Today: no map loader exists.
- After: every bundled Classic Map file loads unchanged into one `ClassicMap`, and a file
  that fails to load raises an error naming it.
- Type: MODEL
- Owner: backend
- Frontier: Bundled map play (`FR-bundled-map-play`), Map load error (`FR-map-load-error`)
- Terms: Classic Map, Item, Robot Target, Dogfight, Game Server Log
- Inputs/outputs: a path to a `.xp` (block grid), `.xp2` (XML polygon) or `.xpd` (gzip
  container holding an `.xp2`) file → `ClassicMap { name, width, height, edgeWrap,
  gravity, walls, bases, fuelStations, decor, itemOptions }`. The bundled set is the 12
  files XPilot Infinity 5.4.0 installs (`lib/maps/Makefile.am`, observed 2026-11-28):
  blood-music, circle2, dodgers-robots, dodgers-legacy, dragon-1.0, ndh, ndh-1.3 (`.xpd`),
  polybloods, sadistic_bastard_v2, spaceball, teamcup (`.xp`), tourmination, copied into
  `maps/`; `--map` takes the base name or a path.
- Invariants and failures: map files are never modified. Unsupported objects (cannons,
  wormholes, balls, ball areas and targets, treasures, and any other kind) are ignored
  with one startup warning per kind, `map.object-skipped kind=<kind> count=<n>` (D-008).
  Decor is drawn without collision. Team options are ignored (A-20); robot options are
  ignored (A-19). A missing, unreadable or unparsable file throws `ClassicMapLoadError`
  naming the file and, where known, the line.
- Depends on: `BEHAVIOR-build-and-check-project`
- Acceptance checks:
  1. `node --test` loads each of the 12 files and asserts at least one base, a non-empty
     wall set, and the `name` from the file's `mapname` option.
  2. A truncated `ndh.xp2` and a missing name each raise `ClassicMapLoadError` containing
     the path.
  3. Loading `ndh` (cannons, wormholes) logs exactly one `map.object-skipped` line per
     kind.
  4. `sha256sum maps/*` equals the upstream hashes in `maps/SOURCES.md`.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Classic Map" facet; `maps/SOURCES.md` (new:
  upstream path, tag, hash, license per file).
- Non-goals: non-bundled map files are not promised to load; map editing.

### Match model (`MODEL-match`)

- Meaning: the one continuous Match a Game Server runs, with its Players, Robots, Ships
  and the counts the Scoreboard shows.
- Today: none.
- After: one `Match` per process holds every Player (present or held), every Robot, their
  Ships and the tick, enforces the Player Limit and Robot Target counts, and keeps only
  the Player data the PRD allows.
- Type: MODEL
- Owner: backend
- Frontier: Free-for-all scoring (`FR-ffa-scoring`), Robot top-up (`FR-robot-top-up`),
  Player limit (`FR-player-limit`), Minimal player data (`FR-minimal-player-data`), Ship
  flight (`FR-ship-flight`), Respawn (`FR-respawn`), Item pickup (`FR-item-pickup`),
  Reconnect grace (`FR-reconnect-grace`)
- Terms: Match, Player, Robot, Ship, Scoreboard, Score, Kill, Death, Display Name, Robot
  Target, Player Limit, Join Token, Item, Respawn, Reconnect Grace
- Inputs/outputs:
  - `Match { tick, map: ClassicMap, players: Map<joinId, Player>, robots: Robot[], ships:
    Ship[] }`.
  - `Player { joinId, playerId: string | null, displayName, kills, deaths, score,
    connection: "present" | "held" }`. `joinId` is a server-generated internal key, never
    sent to clients or webhooks; `playerId` is the Join Token `sub`, or null without
    tokens.
  - `Robot { robotId, name, kills, deaths, score }`.
  - `Ship { id, pilot: { kind: "player", joinId } | { kind: "robot", robotId }, x, y, vx,
    vy, heading, fuel, shieldOn, items: Record<ItemKind, number>, life: "flying" |
    "destroyed" | "held", respawnAtTick? }`.
  - `ScoreboardEntry { shipId, name, robot, kills, deaths, score }` is built from Players
    and Robots for each `scoreboard` message, never stored; Players and Robots hold the
    only copy of the counts.
- Invariants and failures: `players.size ≤ playerLimit`, counting held Players (D-002);
  `robots.length = max(0, robotTarget − players.size)` after each tick (D-001, A-18);
  only `flying` Ships collide, are drawn or appear in Snapshots; a `held` Ship has no
  position and respawns at a base on resume; fuel stays within 0 and the tank capacity;
  item counts stay within classic maximums; a removed Player leaves the Match and either
  passes to the Results outbox or is discarded (D-005); Robots never reach Results
  Deliveries (D-004).
- Depends on: `MODEL-classic-map`
- Acceptance checks (unit tests):
  1. Adding a Player at the limit throws `PlayerLimitReached`, counting a held Player.
  2. After adding and removing Players the Robot count equals `max(0, target − players)`.
  3. `Player` has no fields beyond those listed (type-level test).
  4. A `held` or `destroyed` Ship is absent from `buildSnapshot` output.
  5. Fuel clamps at 0 and at capacity.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Match", "Ship", "Player", "Scoreboard"
  facets.
- Non-goals: several Matches per process; persistence across restarts; custom ship shapes.

### Game Message protocol (`CONTRACT-game-message`)

- Meaning: the JSON messages the browser client and the Game Server exchange over one
  WebSocket.
- Today: none.
- After: the client connects to `/play` on the Game URL's host and port and exchanges the
  Game Messages below, typed once in `src/protocol/game-message.ts` and shared by both
  sides.
- Type: CONTRACT
- Owner: backend
- Frontier: Name entry and Join (`FR-name-entry-join`), Ship flight (`FR-ship-flight`),
  Free-for-all scoring (`FR-ffa-scoring`), Explicit leave (`FR-explicit-leave`),
  Reconnect grace (`FR-reconnect-grace`), Text game state (`FR-text-state`)
- Terms: Game Message, Protocol Version, Join Request, Welcome, Join Refusal, Player Input,
  Snapshot, Resume Key, Display Name, Join Token, Leave, Scoreboard, Classic Map
- Inputs/outputs:
  - Client to server: Join Request `{ type: "join", protocol, name, token?, resumeKey? }`;
    Player Input `{ type: "input", seq, controls, turn? }` where `controls` is a bit set
    of turn left, turn right, thrust, fire, shield (no Item controls, D-006) and `turn`
    comes from the mouse; `{ type: "leave" }`.
  - Server to client: Welcome `{ type: "welcome", protocol, shipId, resumeKey, map,
    tickRate }` where `map` is the geometry to draw; Join Refusal `{ type: "refused",
    reason, message }`; Snapshot `{ type: "snapshot", tick, self: { fuel, shieldOn, items,
    life, respawnInMs? }, ships, shots, items, explosions }` listing every `flying` Ship,
    shot, explosion and Item on the Map with positions rounded to integers (A-8);
    `{ type: "scoreboard", entries }` on change, at most once per 500 ms.
  - Transport: `ws` on the same HTTP server (A-7), JSON text frames, `maxPayload` 4 KiB;
    Snapshots at 30 Hz from a 60 Hz simulation (A-8).
- Invariants and failures: the first client message must be a Join Request within 10 s;
  anything else, malformed JSON, or silence closes the socket with code 1008. A message
  over 4 KiB closes the socket. A different `protocol` gets Join Refusal
  `protocol-mismatch`. Player Input before `welcome` is ignored.
- Depends on: `MODEL-match`
- Acceptance checks (Node test client with the global `WebSocket` against a test Game
  Server):
  1. Join receives `welcome`, then a Snapshot within 1 s; `leave` closes the socket.
  2. A bad first message gets close code 1008.
  3. No message for 10 s (fake clock) gets close code 1008.
  4. A 5 KiB message closes the socket.
  5. A wrong `protocol` gets `protocol-mismatch`.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Game Message protocol" facet.
- Non-goals: binary encoding, delta compression, client prediction, culling.

### Join Token contract (`CONTRACT-join-token`)

- Meaning: the format a Host's platform uses to issue Join Tokens and the checks the Game
  Server applies.
- Today: none.
- After: with a Verification Key set, a Join Token is a compact JWS signed with Ed25519
  (`alg: "EdDSA"`) carrying `room`, `sub`, `name`, `exp`, accepted only when signature,
  `room` and `exp` all check out.
- Type: CONTRACT
- Owner: backend
- Frontier: Join Token admission (`FR-token-admission`), Minimal player data
  (`FR-minimal-player-data`)
- Terms: Join Token, Verification Key, Room ID, Display Name, Game URL, Player
- Inputs/outputs: the token string from the Join Request → `JoinTokenClaims { room, sub,
  name, exp }` or a rejection. The platform passes it in the Game URL fragment
  (`#token=<jwt>`), never in a request line or Referer (A-9). Verification uses
  `node:crypto` `verify` with the Ed25519 public key; no JWT library.
- Invariants and failures: reject when `alg` is not `EdDSA`, the signature fails, `room`
  differs from `--room-id`, `exp` is past (no skew allowance), or a claim is missing. Every
  rejection yields `not-admitted`; the reason is logged as `join.refused reason=<code>`
  without the token. Extra claims are ignored and never stored. `sub` becomes the Player's
  `playerId`; `name` only prefills the name entry (D-003). Two live Players may carry the
  same `sub` (two tabs, a reused token); they are separate Players and appear as two rows
  with the same `playerId` (A-24). The client decodes `name` without verifying it, which is
  safe because the server decides admission.
- Depends on: `BEHAVIOR-start-game-server`
- Acceptance checks (unit tests with a test key pair):
  1. Valid token accepted; missing, wrong-signature, wrong-room, expired and `alg: none`
     tokens rejected.
  2. Two Joins with the same valid token both succeed as separate Players.
  3. A log capture over every case shows no token text.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Join Token" facet; README "Join Tokens"
  with a short Node signing example.
- Non-goals: other algorithms, key rotation, JWKS fetching.

### Player connection lifecycle (`STATE-player-connection`)

- Meaning: the server-side states of one Player from Join to removal, including the
  Reconnect Grace.
- Today: none.
- After: each Player is `present`, `held`, or removed; a drop holds the Player for 15
  seconds, a Join Request with the right Resume Key resumes them, and Leave or expiry
  removes them.
- Type: STATE
- Owner: backend
- Frontier: Reconnect grace (`FR-reconnect-grace`), Explicit leave (`FR-explicit-leave`),
  Name entry and Join (`FR-name-entry-join`)
- Terms: Player, Ship, Reconnect Grace, Resume Key, Leave, Join, Player Limit, Score,
  Respawn, Robot Target, Results Outbox
- Inputs/outputs: `welcome` carries a 128-bit random Resume Key. Socket close without
  `leave` sets the Player and Ship `held` (D-002). A Join Request with a held Player's
  Resume Key within 15 s resumes that Player and respawns the Ship at a base; the Join
  Token is not re-checked. `leave` removes at once; expiry removes at 15 s. A removed
  Player is handed to the Results outbox.
- Invariants and failures: an unknown or expired Resume Key is a fresh Join. A Resume Key
  for a `present` Player (second tab) is ignored and treated as a fresh Join (A-11). A
  reconnect within the grace is not a departure (PRF-006).
- Depends on: `MODEL-match`, `CONTRACT-game-message`
- Acceptance checks (integration, fake clock):
  1. Drop and resume at 14 s keeps the Ship ID and Score; the Ship is absent from others'
     Snapshots meanwhile.
  2. Drop and rejoin at 16 s starts at Score 0 as a new Player.
  3. `leave` removes the Player from the next `scoreboard` message.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Player connection lifecycle" diagram.
- Non-goals: resuming in another browser or device.

### Results outbox (`STATE-results-outbox`)

- Meaning: the Results Delivery a Host's webhook receives, and what the Game Server keeps
  and does to send, retry, bound and log those deliveries.
- Today: none.
- After: with a Results Webhook set, one delivery runs at a time at each Results Interval
  and on shutdown; up to 256 departed Players wait until a delivery containing them
  succeeds; failures retry 3 times then log one error; without a webhook, departed
  Players are discarded at removal.
- Type: STATE
- Owner: backend
- Frontier: Results delivery (`FR-results-delivery`), Delivery retry and log
  (`FR-results-retry-log`), Minimal player data (`FR-minimal-player-data`)
- Terms: Results Webhook, Results Delivery, Results Outbox, Results Interval, Delivery
  Retry, Game Server Log, Player, Room ID, Display Name, Join Token, Kill, Death, Score
- Inputs/outputs:
  - Results Delivery: one `POST` with `Content-Type: application/json`; any 2xx is
    success. Body:

    ```json
    {
      "room": "room-42",
      "map": "ndh",
      "sequence": 7,
      "sentAt": "2026-11-28T21:00:00Z",
      "reason": "interval",
      "players": [
        { "playerId": "user-17", "name": "Ava",
          "kills": 4, "deaths": 2, "score": 31, "present": true }
      ]
    }
    ```

    `room` is null without `--room-id`; `reason` is `interval` or `shutdown`; `playerId`
    is the Join Token `sub`, or null without tokens (same-named Players are then not
    distinguishable to the receiver); `present` is false for a departed Player; totals
    are cumulative for the Join; `sequence` rises by one per delivery, including dropped
    ones.
  - State: `{ departed: Player[] (at most 256), inFlight: AbortController | null,
    sequence }`.
  - Departed handling (D-005): with a Results Webhook, a removed Player is appended to
    `departed`; when that would exceed 256, the oldest is dropped and one line is logged,
    `results.departed-dropped join_id=<joinId>` (ERROR). Without a Results Webhook, a
    removed Player is discarded at removal.
  - Sending: on each interval tick with nothing in flight, build a delivery from present
    Players plus `departed`; attempt, then retry after 1 s, 2 s, 4 s with a 5 s timeout
    per attempt (A-10). Each failed attempt logs `results.retry webhook=<url> attempt=<n>
    error=<status or message>` (WARN); after the third retry, `results.dropped
    webhook=<url> sequence=<n> error=<…>` (ERROR) once. On success, remove from
    `departed` exactly the Players that delivery contained.
  - Shutdown (SIGINT or SIGTERM): stop admitting Joins, abort any in-flight interval
    delivery (the shutdown delivery is a superset, because totals are cumulative and
    `departed` changes only on success), send one `shutdown` delivery with the same retry
    policy, then exit 0. Worst case: 4 attempts × 5 s + 1 + 2 + 4 s = 27 s. A second
    signal exits at once with code 1, logging `results.dropped … error=forced-exit` if the
    shutdown delivery had not succeeded (A-26). Without a webhook, shutdown exits at once.
- Invariants and failures: deliveries never run concurrently; an interval tick during a
  delivery is skipped; webhook calls never block the simulation loop; logs show the
  webhook as scheme, host and path only (userinfo and query removed); Robots and any data
  beyond the body above never appear.
- Depends on: `STATE-player-connection`, `CONTRACT-join-token`
- Acceptance checks (fake clock and a local HTTP stub):
  1. A schema test asserts the exact key set of the body and of each player row; a Robot
     in the Match is absent.
  2. Interval 60 s: deliveries at 60 s and 120 s; SIGTERM sends one with `reason:
     "shutdown"` and the process exits 0.
  3. `--results-interval 10` delivers every 10 s.
  4. Webhook returning 500: 3 `results.retry` lines then one `results.dropped` line.
  5. A Player who leaves during an outage appears with `present: false` in the first
     delivery after recovery, with correct totals, and not in the next.
  6. With a webhook that always fails, 257 departures leave 256 in `departed` and log one
     `results.departed-dropped` line for the oldest.
  7. Without a webhook, a Player's removal leaves `departed` empty.
  8. A second SIGTERM during a hanging shutdown delivery exits at once and logs
     `results.dropped` with `error=forced-exit`.
  9. With a webhook URL `https://u:p@hook.test/s3cret?k=v`, log lines contain
     `https://hook.test/s3cret` and neither `u:p` nor `k=v`.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Results Delivery" contract facet and
  "Results Delivery flow" diagram; README "Results Webhook".
- Non-goals: request signing (A-10), per-kill events, persisting the outbox to disk.

### Client screen flow (`STATE-client-screen`)

- Meaning: the browser client's screens and the transitions between them.
- Today: none.
- After: the client moves between name entry, joining, playing, refused, reconnecting and
  disconnected screens, driven only by Game Messages and socket events.
- Type: STATE
- Owner: frontend
- Frontier: Name entry and Join (`FR-name-entry-join`), Join Token admission
  (`FR-token-admission`), Player limit (`FR-player-limit`), Reconnect grace
  (`FR-reconnect-grace`), Explicit leave (`FR-explicit-leave`)
- Terms: Join, Join Request, Welcome, Join Refusal, Display Name, Join Token, Resume Key,
  Leave, Game URL, Protocol Version
- Inputs/outputs:
  - Name entry: shown on load; prefilled from the token's `name` claim when `#token=` is
    present; Join sends a Join Request.
  - Joining: "Joining…" until `welcome` or Join Refusal.
  - Playing: canvas and text state; a Leave button and the `Escape` menu send `leave`.
  - Refused: the refusal text on the name-entry screen.
  - Reconnecting: on unexpected close, retry every 2 s for up to 15 s with the Resume Key
    from sessionStorage (A-11); a reload also resumes.
  - Disconnected: after 15 s, "Disconnected" with a Join button that starts fresh.
- Invariants and failures: the Resume Key is cleared on `leave` and on Disconnected; the
  token is read from the fragment, which is then removed with `history.replaceState`.
- Depends on: `CONTRACT-game-message`
- Acceptance checks (Playwright against a local Game Server):
  1. Broadband Join (proposed for AC-join-30s, decision request 1): the browser reaches
     the Game Server through a local delay proxy (`node:net`, 50 ms each way, so 100 ms
     round trip for both HTTP and the WebSocket), with Chromium throughput throttled to
     25 Mbit/s down and 3 Mbit/s up. Page load to interactive name entry is under 5 s;
     pressing Join to the first drawn Snapshot is under 2 s. Throughput throttling is
     known to reach HTTP only (F-12), so Snapshot bandwidth is measured by the load check
     instead.
  2. With a token in the fragment, the name field shows the token's name and is editable.
  3. The four refusal texts appear; "Server full" at the limit.
  4. Reload within 15 s resumes with the same Score; after 16 s, Disconnected.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Player connection lifecycle" diagram.
- Non-goals: lobby, server browser.

### Start the Game Server with one command (`BEHAVIOR-start-game-server`)

- Meaning: one command parses the Game Server Options, loads the Map, opens one port for
  the client, WebSocket and Health Check, and prints the Game URL.
- Today: none.
- After: `xpilot-arcade --map <name> [options]` validates every option, prints `Game
  Server running <map name> — share http://<host>:<port>/` within 5 seconds, and answers
  the Health Check, or exits 1 with one error naming the bad option or Map file.
- Type: BEHAVIOR
- Owner: backend
- Frontier: One-command start (`FR-server-start-command`), Map load error
  (`FR-map-load-error`), Bundled map play (`FR-bundled-map-play`), Health check
  (`FR-health-check`), Robot top-up (`FR-robot-top-up`), Player limit (`FR-player-limit`),
  Join Token admission (`FR-token-admission`), Results delivery (`FR-results-delivery`),
  Minimal player data (`FR-minimal-player-data`)
- Terms: Game Server, Game URL, Classic Map, Game Server Options, Game Server Log, Health
  Check, Robot Target, Player Limit, Verification Key, Room ID, Results Webhook, Results
  Interval
- Inputs/outputs:
  - Game Server Options (`node:util` `parseArgs`, no dependency; `--help` prints this
    table):

    | Option | Default | Meaning |
    | --- | --- | --- |
    | `--map <name>` | required | bundled Classic Map base name, or a map file path |
    | `--port <n>` | 8080 | HTTP, WebSocket and Health Check port |
    | `--robot-target <n>` | 8 | total Ships Robots fill to (A-12) |
    | `--player-limit <n>` | 16 | maximum Players, including held ones (A-12) |
    | `--verification-key <path>` | off | Ed25519 public key (PEM); turns Join Token checks on |
    | `--room-id <id>` | none | required with `--verification-key`; tokens must name it |
    | `--results-webhook <url>` | off | http(s) URL for Results Deliveries |
    | `--results-interval <s>` | 60 | positive integer seconds between deliveries |

  - One `node:http` server serves files from `dist/client/` (paths resolved inside that
    directory; anything outside is 404), the WebSocket upgrade at `/play`, and the Health
    Check: `GET /healthz` → `200 { status: "ok", version }`; after a shutdown signal `503
    { status: "stopping", version }` until exit; other methods `405`. The server listens
    only after the Map loads, so any answer means ready.
  - The Game URL uses the first non-internal IPv4 address (or `localhost`) and the port.
  - Game Server Log (A-15): plain lines on stdout (INFO) and stderr (WARN, ERROR), `<ISO
    time> <LEVEL> <event> key=value…`. Events: `server.started`, `map.object-skipped`,
    `map.load-failed`, `join.admitted`, `join.refused`, `player.removed`, `results.retry`,
    `results.dropped`, `results.departed-dropped`, `match.tick-lag`, `server.stopping`.
- Invariants and failures: an unknown option, a bad number, an unreadable key, a
  non-http(s) webhook, or `--verification-key` without `--room-id` exits 1 naming the
  option. No file writes; Display Names and Join Tokens never appear in the log (joins log
  `join_id`).
- Depends on: `MODEL-classic-map`, `BEHAVIOR-build-and-check-project`
- Acceptance checks:
  1. Unit tests of `parseGameServerOptions` for every default and each failure above;
     `--help` lists all eight options.
  2. A test spawns the built binary for each of the 12 bundled Maps, waits for
     `server.started`, joins with the test client, receives a Snapshot with at least one
     Ship, and stops it (AC-maps-load, AC-start-one-command). "Playable" here means spawn,
     fly, collide and score (decision request 5).
  3. A broken map file makes the process exit 1 with stderr containing its path.
  4. `GET /healthz` is 200 with exactly `status` and `version` in under 100 ms; `POST` is
     405; during shutdown it is 503.
  5. A raw request for `/../package.json` and `/%2e%2e/package.json` gets 404.
  6. A log capture over a Join and Leave contains no Display Name.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Today → After", context diagram, "Game
  Server Options" and "Health Check" facets; README options table (owned by
  `BEHAVIOR-document-self-hosting`).
- Non-goals: HTTPS inside the Game Server (Hosts put a proxy in front); environment
  variable or config-file options; metrics endpoints.

### Simulate Ship flight (`BEHAVIOR-simulate-ship-flight`)

- Meaning: the fixed-tick physics that moves Ships, shots and explosions on the Map, and
  the fuel Ships spend and regain.
- Today: none.
- After: at 60 ticks per second, Ships thrust and turn from Player Input, Map gravity and
  walls act on them, shots fly and hit, explosions push and damage nearby Ships, and fuel
  stations refuel Ships, using constants ported from XPilot Infinity 5.4.0 defaults.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Ship flight (`FR-ship-flight`), Bundled map play (`FR-bundled-map-play`)
- Terms: Ship, Classic Map, Player Input, Match, Respawn
- Inputs/outputs: `stepMatch(match, inputs)` is pure and deterministic for the same inputs
  and seed. 60 Hz follows Infinity's `framesPerSecond` default (observed:
  `src/server/cmdline.c` line 2045 @ 5.4.0). Wall contact follows the Map's
  `allowplayercrashes` and bounce options. A `flying` Ship within a fuel station's range
  gains fuel each tick at the ported rate, up to capacity; a Respawn restores full fuel;
  at 0 fuel, actions that cost fuel (thrust, fire, shield) do nothing while turning still
  works (A-23).
- Invariants and failures: the loop never awaits I/O; once a minute the Game Server Log
  records `match.tick-lag max_ms=<n>`, which the load check reads.
- Depends on: `MODEL-match`, `MODEL-classic-map`
- Acceptance checks (unit tests, proposed for PRF-005):
  1. Thrust raises speed along the heading and burns fuel; turning changes heading; a
     coasting Ship accelerates with Map gravity; a Ship flying into a wall crashes or
     bounces per the Map option; a shot that reaches a Ship hits it; an explosion damages
     a Ship within its radius; edge wrap moves a Ship to the opposite edge.
  2. Fuel: a Ship parked at a fuel station gains fuel up to capacity; a respawned Ship has
     full fuel; at 0 fuel, thrust leaves velocity unchanged apart from gravity.
  3. Two runs with the same inputs and seed are identical after 600 ticks.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Ship" facet.
- Non-goals: parity with the reference server (D-1.3, D-2.1).

### Resolve Dogfight Kills and Respawns (`BEHAVIOR-resolve-dogfight-kills`)

- Meaning: who scored when a Ship is destroyed, and how the Ship comes back.
- Today: none.
- After: any Ship can damage any other; each destruction gives its pilot a Death and a
  Kill to the other Ship that caused it, updates Scores by classic XPilot scoring, and the
  Ship respawns at a base after the classic delay with its Score kept.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Free-for-all scoring (`FR-ffa-scoring`), Respawn (`FR-respawn`)
- Terms: Dogfight, Ship, Kill, Death, Score, Scoreboard, Respawn, Robot
- Inputs/outputs: `resolveDogfightHits` emits `{ victim, killer? }`; `recordKill`,
  `recordDeath` and `scoreKill` update the Player or Robot; the `scoreboard` message
  follows within 500 ms.
- Invariants and failures: a wall crash or self-inflicted destruction is a Death with no
  Kill (D-004, A-21); a Robot's kill is a Death for the Player (D-004); team immunity
  never applies (A-20); the Score formula follows Infinity's scoring code (F-1, read in
  the spike). Spawn picks a free base, or the least recently used base when all are
  occupied (A-25).
- Depends on: `BEHAVIOR-simulate-ship-flight`, `MODEL-match`
- Acceptance checks:
  1. Unit: Ship A destroys Ship B, A's Kills and B's Deaths rise by one and Scores move per
     the formula; a wall crash adds a Death only; a destroyed Ship is `flying` again after
     the delay with the same Score.
  2. Unit: with every base occupied, a respawn uses the least recently used base.
  3. Integration: two test clients see the Scoreboard change within 1 s of a Kill
     (AC-dogfight-score).
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Scoreboard" facet.
- Non-goals: limited lives, rounds.

### Top up the Match with Robots (`BEHAVIOR-top-up-robots`)

- Meaning: Robots fill the Match to the Robot Target, leave as Players join, come back as
  Players leave, and fly and fight.
- Today: none.
- After: with Robot Target N and P Players (present or held), the Match holds max(0, N −
  P) Robots within one tick of any change, and each Robot flies, avoids walls and attacks
  the nearest Ship using a reduced port of the classic default robot.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Robot top-up (`FR-robot-top-up`)
- Terms: Robot, Robot Target, Match, Ship, Scoreboard, Player
- Inputs/outputs: `topUpRobots(match, robotTarget)`; names from the bundled `robots.txt`.
  A Robot that leaves is removed from the Scoreboard.
- Invariants and failures: the newest Robot leaves first; Robots never count against the
  Player Limit; a Robot Target of 0 means no Robots.
- Depends on: `MODEL-match`, `BEHAVIOR-simulate-ship-flight`
- Acceptance checks:
  1. Unit (AC-robots-fill): target 4, 0 Players → 4 Robots; 1 Player joins → 3 Robots and
     4 Ships; that Player held → still 3; Player removed → 4.
  2. Reduced-Robot acceptance, not parity: a seeded 3,600-tick (60 s) run of 4 Robots on
     `ndh` records at least one Kill, and every Robot is at some point more than 500 world
     units from its spawn point (the distance may be retuned in the spike, F-10).
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Match" facet.
- Non-goals: robot difficulty settings, external robot controllers.

### Spawn and apply Items (`BEHAVIOR-spawn-and-apply-items`)

- Meaning: Items appear according to the Map's item options, and a Ship that touches one
  gains its classic effect.
- Today: none.
- After: the Game Server spawns exactly six Item kinds, fuel, tank, wide angle, rear shot,
  afterburner and armor (D-006), at the rates the Map's item options give, and a pickup
  applies the classic effect.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Item pickup (`FR-item-pickup`)
- Terms: Item, Ship, Classic Map, Snapshot
- Inputs/outputs: `spawnItems(match)` per tick from `itemOptions`; `pickUpItem(ship,
  item)` on contact. Effects: fuel adds fuel up to capacity; tank raises capacity (tank
  detaching is out); wide angle adds side shots; rear shot adds a rear shot; afterburner
  raises thrust power; armor absorbs hits. None needs an activation key. Other kinds never
  spawn and are logged once as `map.object-skipped kind=item:<name>`.
- Invariants and failures: counts stay within classic maximums; a Map with `itemprobmult`
  0 (for example `dodgers-robots`) spawns no Items.
- Depends on: `MODEL-match`, `BEHAVIOR-simulate-ship-flight`
- Acceptance checks (proposed for PRF-005):
  1. Per kind, a unit test that pickup changes the Ship as stated above.
  2. A 10,000-tick run on `ndh` spawns at least one Item and only the six kinds; the same
     run on `dodgers-robots` spawns none.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Ship" facet.
- Non-goals: any other Item kind.

### Admit or refuse a Join (`BEHAVIOR-admit-players`)

- Meaning: the Game Server's checks on a Join Request, in a fixed order.
- Today: none.
- After: a Join Request is checked for Protocol Version, Resume Key, Display Name, Join
  Token (with a Verification Key), and Player Limit, in that order, and is either admitted
  with `welcome` or refused with one Join Refusal reason.
- Type: BEHAVIOR
- Owner: backend
- Frontier: Name entry and Join (`FR-name-entry-join`), Join Token admission
  (`FR-token-admission`), Player limit (`FR-player-limit`), Minimal player data
  (`FR-minimal-player-data`)
- Terms: Join, Join Request, Welcome, Join Refusal, Protocol Version, Resume Key, Display
  Name, Join Token, Verification Key, Player Limit, Player, Ship
- Inputs/outputs: Display Name rule (A-12): trimmed, 1 to 16 characters, no control
  characters; duplicates allowed. Admission adds the Player, spawns the Ship, and sends
  `welcome`; refusal sends Join Refusal and closes the socket.
- Invariants and failures: a matching Resume Key skips the token and limit checks; a
  refused Join never changes the Match.
- Depends on: `CONTRACT-join-token`, `STATE-player-connection`, `MODEL-match`
- Acceptance checks: integration tests: with a key set, missing, invalid and expired
  tokens get `not-admitted` (AC-token-refused); at the limit, `server-full`
  (AC-server-full), with a held Player's slot counted; a 17-character name gets
  `invalid-name`; a valid Join receives `welcome` and a Snapshot.
- Architecture impact: update
- Durable docs/ADRs: architecture-overview.md "Join flow" diagram.
- Non-goals: bans, rate limiting.

### Render the Match view (`BEHAVIOR-render-match-view`)

- Meaning: what the Player sees while playing: the Map, Ships, shots, Items, the
  Scoreboard, and essential state as text.
- Today: none.
- After: the client draws Snapshots on a Canvas 2D view centered on the Player's Ship,
  about 100 ms behind the newest Snapshot, shows the Scoreboard and the text state, never
  flashes, and draws every Display Name as text.
- Type: BEHAVIOR
- Owner: frontend
- Frontier: Text game state (`FR-text-state`), No rapid flashing (`FR-no-rapid-flash`),
  Free-for-all scoring (`FR-ffa-scoring`), Ship flight (`FR-ship-flight`), Minimal player
  data (`FR-minimal-player-data`)
- Terms: Snapshot, Welcome, Scoreboard, Score, Ship, Item, Classic Map, Respawn, Kill,
  Death, Display Name
- Inputs/outputs: `welcome.map`, Snapshots, `scoreboard` messages. The text state is a DOM
  region with `aria-live="polite"` updated at most twice a second (for example "Score 31 ·
  Fuel 72% · Shield off", "Destroyed — respawning in 3 s").
- Invariants and failures: explosions and hits are drawn around the object, never as a
  full-canvas flash; mean canvas luminance changes by more than 10% no more than 3 times
  in any second (WCAG 2.3.1); a Snapshot gap over 500 ms shows "Connection unstable".
  Display Names (typed or from a token) are written with `textContent` or `fillText`,
  never as HTML.
- Depends on: `CONTRACT-game-message`
- Acceptance checks (Playwright, proposed for PRF-005):
  1. After scripted fire, death and respawn the text-state region shows Score, fuel,
     shield and respawn texts.
  2. During a scripted explosion, an in-page sampler (`requestAnimationFrame` reading a
     downsampled `getImageData` of the canvas) finds no more than 3 mean-luminance
     changes over 10% in any 1-second window.
  3. The Scoreboard lists Robots and Players with Kills, Deaths, Score.
  4. A Player named `<img src=x onerror=alert(1)>` appears literally on the Scoreboard and
     no `img` element is created.
- Architecture impact: none
- Durable docs/ADRs: none
- Non-goals: WebGL, sound, textures.

### Send Player Input from keys and mouse (`BEHAVIOR-send-player-input`)

- Meaning: turning held keys and mouse movement into Player Input, with Control Bindings
  the Player can change in the Settings Panel and that the browser remembers.
- Today: none.
- After: while playing, the client sends Player Input when held controls change and at
  least every 100 ms; every control can be rebound in the Settings Panel, which also
  shows the controls reference; bindings persist in localStorage and default to the
  classic XPilot keys; with pointer lock, the mouse turns and the left button fires.
- Type: BEHAVIOR
- Owner: frontend
- Frontier: Ship flight (`FR-ship-flight`), Control rebinding (`FR-control-rebinding`)
- Terms: Player Input, Control Binding, Settings Panel, Ship
- Inputs/outputs: `ControlBinding { control: Control, key: string (KeyboardEvent.code) }`
  stored as JSON under `controlBindings.v1`; `controls` bit set and `turn` per
  `CONTRACT-game-message`. Defaults are the XPilot Infinity 5.4.0 client defaults (F-2);
  the examples turn left `KeyA`, turn right `KeyS`, thrust `ShiftLeft`, fire `Enter`,
  shield `Space` are to be confirmed by F-2. "Reset to defaults" restores them.
- Invariants and failures: one key per control; binding a key in use swaps the two
  controls and says so; unreadable storage falls back to defaults silently; keys are
  released when the window loses focus; game keys do nothing while a menu or text field
  has focus.
- Depends on: `CONTRACT-game-message`
- Acceptance checks:
  1. Unit test of the key-to-controls mapping.
  2. Playwright: holding the thrust key sends the thrust bit; blur sends all-released.
  3. Playwright (AC-rebind): rebind thrust to `KeyW`, reload, hold `KeyW`, and Player
     Input has the thrust bit; the Settings Panel lists every control with its key.
- Architecture impact: none
- Durable docs/ADRs: none
- Non-goals: gamepad, touch, per-account sync.

### Make menus keyboard and screen-reader accessible (`BEHAVIOR-make-menus-accessible`)

- Meaning: everything outside the game canvas is usable by keyboard and screen reader and
  meets WCAG 2.2 AA contrast.
- Today: none.
- After: name entry, refusal and status messages, the Leave menu, and the Settings Panel
  are native HTML controls with labels, visible focus and AA contrast; status changes are
  announced.
- Type: BEHAVIOR
- Owner: frontend
- Frontier: Accessible menus and screens (`FR-accessible-ui`)
- Terms: Settings Panel, Join Refusal, Display Name, Leave
- Inputs/outputs: HTML `form`, `label`, `button`, `dialog`; refusals in a `role="alert"`
  region.
- Invariants and failures: no keyboard trap; `Escape` closes dialogs.
- Depends on: `STATE-client-screen`, `BEHAVIOR-send-player-input`
- Acceptance checks (proposed for PRF-005):
  1. `@axe-core/playwright` with `wcag2a`, `wcag2aa`, `wcag22aa` reports zero violations on
     name entry, each refusal, the Leave menu and the Settings Panel.
  2. A keyboard-only run (Tab, Enter, Escape) joins, opens the Settings Panel, rebinds a
     control and leaves.
- Architecture impact: none
- Durable docs/ADRs: none
- Non-goals: an accessible version of the canvas game.

### Show the Source Link (`BEHAVIOR-show-source-link`)

- Meaning: the client links to the exact source and license of the build it runs.
- Today: none.
- After: the name-entry screen and the Settings Panel show "Source (GPL-2.0-or-later)"
  linking to the release tag's source and a "License" link to the GPL text; a development
  build says "development build" and links to the repository.
- Type: BEHAVIOR
- Owner: frontend
- Frontier: Client source link (`FR-client-source-link`)
- Terms: Source Link, Release Artifact, Settings Panel
- Inputs/outputs: `SourceInfo { version, sourceUrl, release: boolean }` injected at build
  time (esbuild `define`): release builds use `<repo>/tree/v<version>`.
- Invariants and failures: none beyond the injected values; the release workflow guards the
  tag (see `BEHAVIOR-publish-tagged-release`).
- Depends on: `BEHAVIOR-build-and-check-project`
- Acceptance checks: Playwright finds both links on name entry and in the Settings Panel
  (AC-source-link).
- Architecture impact: none
- Durable docs/ADRs: none

### Build and check every change (`BEHAVIOR-build-and-check-project`)

- Meaning: the project skeleton and the checks every pull request must pass.
- Today: no package manifest, build, or CI.
- After: one `package.json` (Node 24 LTS, ESM, placeholder name `xpilot-arcade`, `bin`
  entry) with `npm run build` (tsc for server code into `dist/`, esbuild for the client
  bundle), `npm run check` (type-check plus `node --test`), `npm run e2e` (Playwright), and
  a GitHub Actions workflow running them on every pull request.
- Type: BEHAVIOR
- Owner: infrastructure
- Frontier: Tagged release artifacts (`FR-tagged-release`) (enabling: every acceptance
  check runs through it)
- Terms: Game Server, Release Artifact
- Inputs/outputs: runtime dependency `ws`; dev dependencies `typescript`, `esbuild`,
  `@types/node`, `@types/ws`, `@playwright/test`, `@axe-core/playwright` (A-6, A-14).
  `tsconfig` sets `erasableSyntaxOnly` and `rewriteRelativeImportExtensions`, so source
  uses only erasable syntax (no `enum`, no parameter properties, `import type` for types,
  `.ts` import extensions) that Node 24 runs directly.
- Invariants and failures: `package-lock.json` committed; `npm ci` on a clean clone
  succeeds; the published tarball holds compiled JS from `dist/`, because Node refuses
  type stripping under `node_modules`; the GPL notice and upstream credits stay in the
  README and `LICENSE`.
- Depends on: none
- Acceptance checks:
  1. The pull-request workflow runs build, check and e2e and passes on the skeleton.
  2. `node --test` runs the simulation tests both from `src/` (`.ts`) and from the built
     `dist/` (`.js`).
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Release and hosting" diagram.
- Non-goals: monorepo tooling, linters beyond `tsc`.

### Publish Release Artifacts from a tag (`BEHAVIOR-publish-tagged-release`)

- Meaning: pushing a version tag publishes the Game Server artifact and the browser client
  bundle, each pointing to its exact source.
- Today: no release process.
- After: pushing `v<version>` runs the release workflow, which checks the tag equals
  `package.json` `version`, runs all checks, builds the client with `release: true`, and
  attaches `xpilot-arcade-<version>.tgz` (`npm pack`: compiled Game Server, built client,
  Maps, `robots.txt`, licenses) and `xpilot-arcade-client-<version>.zip` to a GitHub
  Release whose notes link to the tag's source.
- Type: BEHAVIOR
- Owner: infrastructure
- Frontier: Tagged release artifacts (`FR-tagged-release`), Client source link
  (`FR-client-source-link`)
- Terms: Release Artifact, Game Server, Source Link
- Inputs/outputs: `.github/workflows/release.yml` with permission `contents: write` only.
- Invariants and failures: a tag that does not match `version`, or any failing check,
  publishes nothing.
- Depends on: `BEHAVIOR-build-and-check-project`
- Acceptance checks:
  1. A `v0.0.1-rc.1` tag produces a release with both files.
  2. The built client in that release contains `tree/v0.0.1-rc.1` (AC-source-link).
  3. `npx --yes <tgz URL> --map ndh` on a runner with only Node 24 prints the Game URL
     (F-7).
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Release and hosting" diagram.
- Non-goals: npm registry and container images until Q-name (A-13).

### Document self-hosting in the README (`BEHAVIOR-document-self-hosting`)

- Meaning: the README tells a new Host how to start, choose a Map, and use Join Tokens and
  the Results Webhook.
- Today: the README describes the project and says "Status: planning" (observed:
  README.md).
- After: the README has "Run a Game Server" (Node 24, `npx --yes <tarball URL> --map ndh`,
  the Game URL), the Map list with the note that unsupported objects are ignored and the
  five ball or treasure Maps play as plain Dogfight, the options table, "Join Tokens"
  (format, signing example, duplicate `sub`), "Results Webhook" (payload, retry, the
  256-Player departed cap, the 27 s shutdown worst case so supervisors allow at least
  30 s, the logged scheme-host-path, and that without tokens same-named Players are
  indistinguishable), "Health Check", and credits.
- Type: BEHAVIOR
- Owner: infrastructure
- Frontier: README self-host (`FR-readme-self-host`), One-command start
  (`FR-server-start-command`)
- Terms: Host, Game Server, Classic Map, Game Server Options, Join Token, Results Webhook,
  Results Delivery, Health Check, Game URL
- Inputs/outputs: README.md only.
- Invariants and failures: every option and default in the README matches `--help`.
- Depends on: `BEHAVIOR-publish-tagged-release`, `BEHAVIOR-start-game-server`,
  `CONTRACT-join-token`, `STATE-results-outbox`
- Acceptance checks:
  1. A test compares the README options table with `--help`.
  2. A person who has not seen the repository follows only the README on a clean machine
     and is playing in their own browser in under 10 minutes, timed and recorded
     (AC-selfhost-10min, AC-start-one-command). Evidence: the timed run record.
- Architecture impact: none
- Durable docs/ADRs: README.md
- Non-goals: provider-specific hosting guides.

### Run the Demo Server (`BEHAVIOR-run-demo-server`)

- Meaning: a public Game Server running a tagged release, and the load check that shows it
  holds 8 Players plus Robots for 30 minutes without desync.
- Today: no hosted service (observed: CURRENT_PRODUCT_STATE).
- After: a public HTTPS address serves a tagged release behind a TLS proxy, and the
  scripted load check passes against it.
- Type: BEHAVIOR
- Owner: infrastructure
- Frontier: Public Demo Server (`FR-demo-server`)
- Terms: Demo Server, Game Server, Release Artifact, Player, Robot, Snapshot, Health Check
- Inputs/outputs: `deploy/demo-server/` holds the proxy config and service unit for the
  host chosen under Q-demo-host (written only after that answer; sequenced last);
  `scripts/load-check.ts` connects 8 scripted Players with the global `WebSocket`, sends
  random Player Input, and reports pass or fail plus bytes received per Player.
- Invariants and failures: the Demo Server runs only Release Artifacts; the supervisor's
  stop timeout is at least 30 s; the Health Check is monitored.
- Depends on: `BEHAVIOR-publish-tagged-release`, `BEHAVIOR-start-game-server`
- Acceptance checks (D-007; AC-demo-load):
  1. Over 30 minutes with 8 scripted Players and Robot Target 12: the logged
     `match.tick-lag` never exceeds 100 ms; no scripted Player goes more than 500 ms
     without a Snapshot except during a deliberate drop; no unplanned disconnects. Mean
     downstream bytes per Player are reported as a number with no threshold (F-8).
  2. A person plays from the public address for 5 minutes.
  Evidence: load-check report; Health Check probe log; the release tag running.
- Architecture impact: decision
- Durable docs/ADRs: architecture-overview.md "Release and hosting" diagram;
  `deploy/demo-server/README.md`.
- Non-goals: autoscaling, several rooms.

## Dependency graph

Each requirement's `Depends on` line is the graph; it has no cycles, and `sequence.md`
will draw the PR DAG. Roots: `BEHAVIOR-build-and-check-project`.

## Cross-area contracts

| Contract | Producer | Consumer | Shared surface |
| --- | --- | --- | --- |
| Game Message protocol (`CONTRACT-game-message`) | backend | frontend | `src/protocol/game-message.ts`, `src/protocol/display-name.ts` |
| Source Link build constants (`BEHAVIOR-show-source-link`) | infrastructure (build) | frontend | `SourceInfo` injected by the build |
| Release Artifact contents (`BEHAVIOR-publish-tagged-release`) | infrastructure | Hosts, Demo Server | `npm pack` tarball, client zip |
| Join Token (`CONTRACT-join-token`) | Host platform | backend | JWT claims `room`, `sub`, `name`, `exp` |
| Results Delivery (`STATE-results-outbox`) | backend | Host platform | POST JSON body |
| Health Check (`BEHAVIOR-start-game-server`) | backend | Host orchestrator, Demo Server monitor | `GET /healthz` |

The frontend may not change `src/protocol/`; the backend owns it, and a protocol change
bumps the Protocol Version.

## Facts to verify before build

**Simulation spike.** The first simulation PR must be a time-boxed spike: parse
`ndh.xp2`, fly one Ship with gravity and wall collision in a headless `node:test`, and
fire a shot. It reads and records F-1, F-5, F-10 (and F-11) so the later simulation PRs
build on checked facts. Skeleton, protocol, options, token, results, README and release
work do not wait for it.

| ID | Fact | Status | Owner | Checkpoint |
| --- | --- | --- | --- | --- |
| F-1 | Classic score formula (kill transfer, crash penalty) in XPilot Infinity 5.4.0 scoring code | unknown | backend | simulation spike |
| F-2 | XPilot Infinity 5.4.0 client default keys for the five MVP controls (`src/client/event.c`, `doc/man/xpilot-infinity-sdl.man`) | unknown | frontend | before building `BEHAVIOR-send-player-input` |
| F-3 | `.xpd` layout: header `XPD <n>`, then name/size records with the `.xp2` first (header observed for `ndh-1.3.xpd` only). If hard to parse, `ndh-1.3` becomes a skip candidate, not a parser project. | assumed | backend | before building `MODEL-classic-map` |
| F-5 | Ship, shot, gravity, fuel and item constants ported from Infinity defaults give playable flight at 60 Hz | assumed | backend | simulation spike |
| F-6 | Node 24 `node --test` runs erasable-syntax `.ts` via type stripping, and `ws` works under it | assumed | infrastructure | `BEHAVIOR-build-and-check-project` |
| F-7 | `npx --yes <GitHub release tarball URL> --map ndh` runs the `bin` with only Node 24 | assumed | infrastructure | `BEHAVIOR-publish-tagged-release` check 3 |
| F-8 | JSON Snapshots without culling stay small enough for 8 Players and Robots; reported as a number, not a pass criterion | assumed | backend | `BEHAVIOR-run-demo-server` load check |
| F-9 | The public repository can run GitHub Actions and create Releases | assumed | infrastructure | first workflow run |
| F-10 | The default robot in `src/server/robotdef.c` can be ported in reduced form | assumed | backend | simulation spike |
| F-11 | Which bundled Maps have neither fuel stations nor Fuel Items (for example `dodgers-robots`); on those, Respawn is the only refuel, which A-23 accepts | unknown | backend | simulation spike |
| F-12 | Chromium throughput throttling via Playwright does not reach WebSocket frames (Ponytail, unverified); the delay proxy in `STATE-client-screen` check 1 is correct either way | assumed | frontend | `STATE-client-screen` build |

Observed facts used: the 12 installed Maps and their formats (`lib/maps/Makefile.am` @
5.4.0); object types per Map (element tags in each `.xp2`); 21 Item kinds
(`src/common/item.h` @ 5.4.0); `framesPerSecond` 60 (`src/server/cmdline.c` line 2045 @
5.4.0); the repository is public (`gh repo view`). Accessed 2026-11-28.

## Architecture documentation plan

The published [architecture overview](architecture-overview.md) is the durable
architecture document. No ADR directory exists or is proposed. Model and contract facets
are headed so PR notes can link to them.

### Diagram plan

Skema 0.3.3 is in the run tools: each diagram is a Manifest under
[`diagrams/`](diagrams/) with its SVG beside it, embedded in the overview. Validation for
each: `skema render` exit 0 with no warnings, recorded 2026-11-28 (render for the two changed Manifests, validate for the four unchanged ones).

- Game Server context
  - Purpose: the system boundary: browser client, Game Server, Map files, and the Host's
    optional token issuer, Results Webhook and orchestrator.
  - Type: flowchart (context)
  - Home: overview "Context"; `diagrams/game-server-context.json`
  - Source requirements: `BEHAVIOR-start-game-server`, `CONTRACT-game-message`,
    `CONTRACT-join-token`, `STATE-results-outbox`
- Match domain model
  - Purpose: relationships among Match, Classic Map, Ship, Player, Robot, Item,
    Scoreboard and the Results Delivery built from it.
  - Type: flowchart (domain model)
  - Home: overview "Models"; `diagrams/match-domain-model.json`
  - Source requirements: `MODEL-classic-map`, `MODEL-match`, `STATE-results-outbox`
- Join flow
  - Purpose: the multi-step Join from Game URL to Snapshots, with refusal.
  - Type: sequenceDiagram (ordered Skema flow)
  - Home: overview "Join flow"; `diagrams/join-flow.json`
  - Source requirements: `BEHAVIOR-admit-players`, `CONTRACT-game-message`,
    `STATE-client-screen`
- Results Delivery flow
  - Purpose: interval, POST, retry with backoff, drop and log.
  - Type: sequenceDiagram (ordered Skema flow)
  - Home: overview "Results Delivery flow"; `diagrams/results-delivery-flow.json`
  - Source requirements: `STATE-results-outbox`
- Player connection lifecycle
  - Purpose: client screens and server states from name entry to removal, including the
    Reconnect Grace and where a removed Player goes.
  - Type: stateDiagram-v2 (Skema states)
  - Home: overview "Player connection lifecycle"; `diagrams/player-connection-states.json`
  - Source requirements: `STATE-player-connection`, `STATE-client-screen`,
    `STATE-results-outbox`
- Release and hosting topology
  - Purpose: tag to release workflow to GitHub Release to a Host machine and to the Demo
    Server's TLS proxy and Game Server, beside the local checkout path.
  - Type: flowchart (deployment)
  - Home: overview "Release and hosting"; `diagrams/release-and-hosting-topology.json`
  - Source requirements: `BEHAVIOR-build-and-check-project`,
    `BEHAVIOR-publish-tagged-release`, `BEHAVIOR-run-demo-server`

PR dependency DAG: belongs to `sequence.md` at sequencing.

## Migration and rollout

Greenfield: nothing to migrate. Rollout is the first tagged release, then the Demo Server
on that tag, last in the sequence. The first tag ships with the placeholder name unless
the human wants Q-name answered first.

## Local and hosted configuration

- Local: Node 24 LTS; `npm ci`; `npm run build`; `npm start -- --map ndh`; `npx playwright
  install chromium` for `npm run e2e`.
- Hosted, GitHub: Actions enabled; the release workflow needs `contents: write`.
- Hosted, any Host and the Demo Server: a TLS proxy forwarding HTTP and WebSocket upgrades
  to the Game Server port; a supervisor with a stop timeout of at least 30 s; Health Check
  monitoring. Demo Server provider, DNS name and certificate wait for Q-demo-host.
- No secrets in the repository. A Verification Key is a public key file the Host
  provides.

## Coverage matrix

Each requirement's acceptance-check count and PRD criteria are in the Requirement index;
every requirement has at least one check and appears below.

| Frontier item | Requirements |
| --- | --- |
| One-command start (`FR-server-start-command`) | `BEHAVIOR-start-game-server`, `BEHAVIOR-document-self-hosting` |
| Bundled map play (`FR-bundled-map-play`) | `MODEL-classic-map`, `BEHAVIOR-start-game-server`, `BEHAVIOR-simulate-ship-flight` |
| Map load error (`FR-map-load-error`) | `MODEL-classic-map`, `BEHAVIOR-start-game-server` |
| Name entry and Join (`FR-name-entry-join`) | `STATE-client-screen`, `BEHAVIOR-admit-players`, `CONTRACT-game-message`, `STATE-player-connection` |
| Ship flight (`FR-ship-flight`) | `BEHAVIOR-simulate-ship-flight`, `MODEL-match`, `CONTRACT-game-message`, `BEHAVIOR-send-player-input`, `BEHAVIOR-render-match-view` |
| Free-for-all scoring (`FR-ffa-scoring`) | `BEHAVIOR-resolve-dogfight-kills`, `MODEL-match`, `CONTRACT-game-message`, `BEHAVIOR-render-match-view` |
| Respawn (`FR-respawn`) | `BEHAVIOR-resolve-dogfight-kills`, `MODEL-match` |
| Robot top-up (`FR-robot-top-up`) | `BEHAVIOR-top-up-robots`, `MODEL-match`, `BEHAVIOR-start-game-server` |
| Item pickup (`FR-item-pickup`) | `BEHAVIOR-spawn-and-apply-items`, `MODEL-match` |
| Player limit (`FR-player-limit`) | `BEHAVIOR-admit-players`, `MODEL-match`, `BEHAVIOR-start-game-server`, `STATE-client-screen` |
| Explicit leave (`FR-explicit-leave`) | `STATE-player-connection`, `STATE-client-screen`, `CONTRACT-game-message` |
| Reconnect grace (`FR-reconnect-grace`) | `STATE-player-connection`, `STATE-client-screen`, `MODEL-match`, `CONTRACT-game-message` |
| Join Token admission (`FR-token-admission`) | `CONTRACT-join-token`, `BEHAVIOR-admit-players`, `STATE-client-screen`, `BEHAVIOR-start-game-server` |
| Results delivery (`FR-results-delivery`) | `STATE-results-outbox`, `BEHAVIOR-start-game-server` |
| Delivery retry and log (`FR-results-retry-log`) | `STATE-results-outbox` |
| Control rebinding (`FR-control-rebinding`) | `BEHAVIOR-send-player-input` |
| Accessible menus and screens (`FR-accessible-ui`) | `BEHAVIOR-make-menus-accessible` |
| Text game state (`FR-text-state`) | `BEHAVIOR-render-match-view`, `CONTRACT-game-message` |
| No rapid flashing (`FR-no-rapid-flash`) | `BEHAVIOR-render-match-view` |
| Minimal player data (`FR-minimal-player-data`) | `MODEL-match`, `CONTRACT-join-token`, `STATE-results-outbox`, `BEHAVIOR-admit-players`, `BEHAVIOR-start-game-server`, `BEHAVIOR-render-match-view` |
| Health check (`FR-health-check`) | `BEHAVIOR-start-game-server` |
| Tagged release artifacts (`FR-tagged-release`) | `BEHAVIOR-publish-tagged-release`, `BEHAVIOR-build-and-check-project` |
| Client source link (`FR-client-source-link`) | `BEHAVIOR-show-source-link`, `BEHAVIOR-publish-tagged-release` |
| README self-host (`FR-readme-self-host`) | `BEHAVIOR-document-self-hosting` |
| Public Demo Server (`FR-demo-server`) | `BEHAVIOR-run-demo-server` |

## Numbered decisions and consequences

Human decisions in force: D-001 Robot Target is a total Ship count; D-002 held Ship out of
play with its slot held; D-003 the Player types the Display Name; D-004 one continuous
Match, classic scoring, bundled Maps from XPilot Infinity 5.4.0; D-005 departed-Player cap
of 256 with a webhook, discard without one; D-006 six Item kinds; D-007 desync means tick
lag ≤ 100 ms, Snapshot gap ≤ 500 ms, no unplanned disconnects; D-008 unsupported Map
objects ignored with one warning per kind, Demo Server last.

Planner assumptions (A-1 to A-5 belong to the PRD review):

| ID | Choice | Status | Owner | Consequence |
| --- | --- | --- | --- | --- |
| A-6 | One TypeScript package on Node 24 LTS; plain TypeScript Canvas and DOM client, no framework | accepted by review | backend | smallest stack the PRD needs |
| A-7 | `ws` on the same HTTP server and port; JSON text Game Messages; 4 KiB `maxPayload` | accepted with change | backend | one port; debuggable; larger than binary |
| A-8 | Server-authoritative 60 Hz simulation; 30 Hz Snapshots with every `flying` object, integer positions; about 100 ms interpolation; no prediction; no culling | accepted with change | backend | input feels one round trip late; bytes measured in the load check |
| A-9 | Ed25519 JWT verified with `node:crypto`, claims `room`, `sub`, `name`, `exp`, in the URL fragment; plain `exp` check | accepted | backend | Host platforms need an Ed25519 key |
| A-10 | Results Delivery POST with `fetch`, 5 s timeout, backoff 1, 2, 4 s, serialized, unsigned | accepted with change | backend | Hosts keep the webhook URL secret |
| A-11 | Resume Key in sessionStorage: reload resumes; a new tab is a new Player | accepted | frontend | a closed tab does not resume |
| A-12 | Defaults: Robot Target 8, Player Limit 16, port 8080; Display Name 1–16 characters, no control characters, duplicates allowed | accepted | backend | documented in README |
| A-13 | Release Artifacts are GitHub Release assets; the command is `npx --yes <tarball URL> --map <name>` | accepted with change | infrastructure | no registry or name needed before Q-name |
| A-14 | `node:test`, Playwright, `@axe-core/playwright`; GitHub Actions | accepted | infrastructure | three dev dependencies for browser checks |
| A-15 | Plain `time LEVEL event key=value` log lines | accepted | backend | readable and greppable |
| A-18 | Held Players count toward the Robot Target | accepted | backend | no Robot churn during a grace |
| A-19 | A Map's robot options ignored; item options honored | accepted | backend | the Host controls Robot count |
| A-20 | Team options ignored; every Map plays as Dogfight | accepted | backend | team Maps play free-for-all |
| A-21 | A self-inflicted destruction is a Death with no Kill | accepted | backend | matches D-004 |
| A-23 | Fuel stations refuel nearby Ships; Respawn restores full fuel; at 0 fuel only turning works | new (PT-003) | backend | every Map stays playable; Maps with no refuel rely on Respawn (F-11) |
| A-24 | Two live Players may share a Join Token `sub` | new (PT-016) | backend | two Results rows with one `playerId`; the Host decides what that means |
| A-25 | Spawn at a free base, else the least recently used base | new (F-4 verdict) | backend | design choice, not parity |
| A-26 | Shutdown aborts an in-flight interval delivery; a second signal exits at once | new (PT-009) | backend | worst-case shutdown 27 s; nothing lost because totals are cumulative |

A-16 and A-17 are replaced by D-008 and D-006; A-22 is removed (rejected by review).

### Decision requests for the human

1. **What "typical broadband" means** (PRF-007, v1 Decision 4). Proposed: 25 Mbit/s down,
   3 Mbit/s up, 100 ms round trip; pass is page load to name entry under 5 s and Join to
   first drawn Snapshot under 2 s, measured through the delay proxy in `STATE-client-screen`
   check 1. Approve or change.
2. **Proposed checks for PRD gaps** (PRF-005, v1 Decision 6): the physics and fuel checks,
   Items, Leave, Respawn, Health Check, accessibility (axe plus the keyboard-only run),
   text state, flashing, minimal data (departed cap, discard, text-only names), and the
   reduced-Robot check, as written above. Approve as acceptance for those PRD lines.
3. **Demo Server host** (Q-demo-host, v1 Decision 5): provider, domain, who pays. A single
   small VM with a TLS proxy and a supervisor is enough. Blocks only
   `BEHAVIOR-run-demo-server`, sequenced last.
4. **Results identity without tokens** (Q-results-identity, new). Without Join Tokens,
   same-named Players arrive as identical rows (`playerId` null). Planned answer: accept;
   distinguishing them needs a PRD change because the PRD limits results to names, token
   identifiers and stats.
5. **Meaning of "playable"** (AC-maps-load, new). Proposed: spawn, fly, collide and score,
   which follows from D-008; ball and treasure Maps (blood-music, polybloods,
   sadistic_bastard_v2, spaceball, dragon-1.0) play as plain Dogfight. Confirm.

## Rejected review findings

- **PT-004 cut 4, the Terms section** (partly rejected): the published-docs policy
  requires a `## Terms` section in the technical spec, so it stays, shortened to one
  paragraph. The repeated Behaviors prose was cut as proposed.
- **PT-004 cut 5, overview models and contracts as links only** (partly rejected): the
  published-docs policy requires simple object models (names, fields, invariants) and
  contracts in the overview. They now list field names only and link to the spec for
  shapes, which removes the drift risk without dropping the facet.
- **PT-004 cut 2, delete the Dependency graph section** (partly rejected): the heading is
  part of the required spec shape, so it stays as two sentences that point at the
  `Depends on` lines; the duplicated arrow list is gone.
- **PT-006, drop the 2 s Join number or use a fixed sleep** (rejected in favor of another
  fix): a local delay proxy puts the real 100 ms round trip on the WebSocket, so the 2 s
  Join-to-Snapshot number is measured honestly and stays.
- **PT-018, a separate row for the `scoreboard` message** (rejected): the Scoreboard row
  already owns the wire name `scoreboard`; a second row with the same wire name would
  break the one-wire-name-per-row rule that PT-018 itself applies to `type: "join"`.

## Open questions

- **Q-name** (open, from the PRD): the project name. Blocks final artifact and package
  names only; `xpilot-arcade` is the placeholder.
- **Q-demo-host**: decision request 3.
- **Q-results-identity**: decision request 4.
- **Q-webhook-signing** (non-blocking): should Results Deliveries be signed? Planned
  answer: no for the MVP (A-10).
