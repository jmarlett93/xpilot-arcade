# Architecture overview: Core game MVP

Status: planned

## Changed since v1

- Added: Results Outbox and the departed-Player cap (D-005) in "Results Delivery flow"; Welcome message in "Game Message protocol"; local checkout and TLS proxy in "Release and hosting".
- Changed: Player fields are `joinId` (internal), `playerId` (Join Token `sub` or null), and the Results Delivery rows drop `joinId` (Models > Player, Contracts > Results Delivery).
- Changed: Snapshots carry every `flying` object, not only the Player's view; messages are limited to 4 KiB and the first must arrive within 10 s (Contracts > Game Message protocol).
- Changed: Health Check body is `{ status, version }` (Contracts > Health Check).
- Changed: Models and Contracts list field names only and link to the technical spec for shapes (Models, Contracts).
- Changed: shutdown aborts an in-flight delivery, worst case 27 s, second signal exits at once (Results Delivery flow).
- Changed: release-and-hosting topology diagram adds a TLS proxy node, a Demo Server Game Server node, and a local checkout lane (Release and hosting).
- Changed: player-connection-states diagram labels Removed as "to outbox if webhook" (Player connection lifecycle).
- Removed: `joinId` from the Results Delivery contract; Snapshot culling; Health Check fields `sourceUrl`, `map`, `players`, `robots`, `playerLimit`, `uptimeSeconds` (Contracts).

The system after the core game MVP lands. Names come from the [feature
glossary](glossary.md); shapes and checks are in the [technical spec](technical-spec.md).

## Today → After

- Today: the repository holds only product documents, a README, and the GPL license. No
  Game Server, browser client, build, CI, release, or Demo Server (git ls-files @ c2671d1).
- After: one TypeScript package (placeholder name `xpilot-arcade`, Q-name) contains:
  - a Node 24 Game Server that loads one bundled Classic Map and runs one continuous
    Dogfight Match with Robots and six Item kinds at 60 ticks per second;
  - a browser client it serves on the same port, talking Game Messages over one WebSocket
    at `/play`;
  - optional Host hooks: Join Token checks, Results Deliveries to a Results Webhook, and a
    Health Check at `/healthz`;
  - a GitHub Actions release that turns a version tag into Release Artifacts, which Hosts
    and the Demo Server run.

## Context

![Game Server context](diagrams/game-server-context.svg)

The Game Server is the only authority. The browser client draws Snapshots and sends
Player Input. Everything on the Host side is optional and reached only over the network.
Source: [`diagrams/game-server-context.json`](diagrams/game-server-context.json).

### Code layout

| Area | Path | Holds |
| --- | --- | --- |
| backend | `src/simulation/` | pure, deterministic game rules: Classic Map, Match, Ship, Dogfight, Robot, Item, Scoreboard |
| backend | `src/server/` | the Game Server process: options, HTTP, WebSocket, Join, Join Token, player connections, Results Outbox, Health Check, Game Server Log |
| backend | `src/protocol/` | Game Message types and Display Name rules, shared with the client |
| frontend | `src/client/` | screens, Match view, Control Bindings, Settings Panel, Source Link |
| infrastructure | `package.json`, `.github/workflows/`, `maps/`, `deploy/demo-server/` | build, checks, release, bundled assets, Demo Server config |

`src/simulation/` imports nothing from `src/server/` or Node I/O, so the rules can later
be compared against XPilot Infinity without the server.

## Models

![Match domain model](diagrams/match-domain-model.svg)

Source: [`diagrams/match-domain-model.json`](diagrams/match-domain-model.json). Full shapes:
technical spec, Classic Map model and Match model.

### Classic Map

- Fields: `name`, `width`, `height`, `edgeWrap`, `gravity`, `walls`, `bases`,
  `fuelStations`, `decor`, `itemOptions`.
- Invariants: loaded from an unchanged `.xp`, `.xp2` or `.xpd` file; unsupported objects
  ignored with one warning per kind (D-008); team and robot options ignored.

### Ship

- Fields: `id`, `pilot`, position and velocity, `heading`, `fuel`, `shieldOn`, `items`,
  `life` (`flying`, `destroyed`, `held`), `respawnAtTick`.
- Invariants: only `flying` Ships collide or appear in Snapshots; a `held` Ship has no
  position; fuel stations refuel and Respawn restores full fuel.

### Match

- Fields: `tick`, `map`, `players`, `robots`, `ships`.
- Invariants: one per Game Server; Players (present plus held) ≤ Player Limit; Robots =
  max(0, Robot Target − Players).

### Player

- Fields: `joinId` (internal key, never sent), `playerId` (Join Token `sub`, or null),
  `displayName`, `kills`, `deaths`, `score`, `connection` (`present`, `held`).
- Invariants: Display Name and `playerId` are the only personal data. After removal a
  Player waits in the Results Outbox (at most 256) when a Results Webhook is set, and is
  discarded at once otherwise.

### Scoreboard

- Fields per entry: `shipId`, `name`, `robot`, `kills`, `deaths`, `score`, built from
  Players and Robots for each message.
- Invariants: lists Players and Robots; every destruction adds one Death; a Kill only when
  another Ship caused it; classic XPilot scoring.

## Contracts

Full shapes and checks are in the technical spec under the named requirement.

### Game Server Options

- Inputs: `--map`, `--port`, `--robot-target`, `--player-limit`, `--verification-key`,
  `--room-id`, `--results-webhook`, `--results-interval`.
- Outputs: a started Game Server and the Game URL line. Errors: exit 1 naming the bad
  option or Map file. Owner: backend (Start the Game Server with one command).

### Game Message protocol

- Client: Join Request, Player Input, `leave`. Server: Welcome, Join Refusal, Snapshot (30
  Hz, every `flying` object), `scoreboard`.
- Errors: Join Refusal `not-admitted`, `server-full`, `invalid-name`,
  `protocol-mismatch`; close 1008 for a malformed, out-of-order or missing first message
  (10 s); messages over 4 KiB close the socket. Owner: backend; the frontend consumes
  `src/protocol/`.

### Join Token

- Inputs: Ed25519 JWT with `room`, `sub`, `name`, `exp`, in the Game URL fragment
  `#token=`.
- Outputs: admission with `sub` kept as `playerId`; `name` only prefills the name entry.
  Errors: `not-admitted`, logged without the token. Owner: backend (issuer: the Host's
  platform).

### Results Delivery

- Outputs: `POST` JSON `{ room, map, sequence, sentAt, reason, players: [{ playerId, name,
  kills, deaths, score, present }] }`; 2xx is success.
- Errors: non-2xx, network error or 5 s timeout → 3 retries (1, 2, 4 s) → drop and log
  `results.dropped`. Owner: backend (Results outbox; receiver: the Host's platform).

### Health Check

- `GET /healthz` → `200 { status: "ok", version }`; `503 { status: "stopping", version }`
  during shutdown; `405` for other methods. Owner: backend.

### Release Artifacts

- Inputs: a `v<version>` tag equal to `package.json` `version`. Outputs:
  `xpilot-arcade-<version>.tgz` (compiled JS, runnable with `npx --yes`) and
  `xpilot-arcade-client-<version>.zip`. Errors: tag mismatch or failing checks publish
  nothing. Owner: infrastructure.

## Join flow

![Join flow](diagrams/join-flow.svg)

Admission checks run in order: Protocol Version, Resume Key, Display Name, Join Token
(only with a Verification Key), Player Limit. A matching Resume Key skips the token and
limit checks because the slot is already held. Source:
[`diagrams/join-flow.json`](diagrams/join-flow.json).

## Results Delivery flow

![Results Delivery flow](diagrams/results-delivery-flow.svg)

The Results Outbox runs one delivery at a time and never blocks the simulation. Departed
Players are forgotten after a successful delivery that contained them; at most 256 wait,
and the oldest beyond that is dropped with a `results.departed-dropped` line (D-005). On
SIGINT or SIGTERM the Game Server aborts any in-flight delivery, sends one `shutdown`
delivery with the same retries (worst case 27 s), then exits; a second signal exits at
once. Source: [`diagrams/results-delivery-flow.json`](diagrams/results-delivery-flow.json).

## Player connection lifecycle

![Player connection lifecycle](diagrams/player-connection-states.svg)

"Name entry", "Joining" and "Refused" are client screens; "Playing", "Held" and
"Removed" are Game Server states the client mirrors with its playing, reconnecting and
disconnected screens. Held lasts 15 seconds (Reconnect Grace); the Resume Key lives in
the tab's sessionStorage, so a reload resumes and a new tab is a new Player. A removed
Player goes to the Results Outbox only when a Results Webhook is set. Source:
[`diagrams/player-connection-states.json`](diagrams/player-connection-states.json).

## Release and hosting

![Release and hosting topology](diagrams/release-and-hosting-topology.svg)

- Local: a repository checkout runs `npm start -- --map <name>` on plain HTTP port 8080.
- Released: a Host machine runs `npx --yes <tarball URL> --map <name>`; any public Host,
  including the Demo Server, puts a TLS proxy in front that forwards HTTP and WebSocket
  upgrades, with a supervisor stop timeout of at least 30 s. The Demo Server's provider
  and domain are open (Q-demo-host).

Source: [`diagrams/release-and-hosting-topology.json`](diagrams/release-and-hosting-topology.json).
