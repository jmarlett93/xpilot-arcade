# Architecture overview: Core game MVP

Status: planned

The system after the core game MVP lands. Names come from the [feature
glossary](glossary.md); requirement details are in the [technical spec](technical-spec.md).

## Today → After

- Today: the repository holds only product documents, a README, and the GPL license. No
  Game Server, browser client, build, CI, release, or Demo Server (git ls-files @ c2671d1).
- After: one TypeScript package (placeholder name `xpilot-arcade`, Q-name) contains:
  - a Node 24 Game Server process that loads one bundled Classic Map and runs one
    continuous Dogfight Match with Robots and Items at 60 ticks per second;
  - a browser client it serves on the same port, which talks Game Messages over one
    WebSocket at `/play`;
  - optional Host hooks: Join Token checks, Results Deliveries to a Results Webhook, and
    a Health Check at `/healthz`;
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
| backend | `src/simulation/` | pure, deterministic game rules: Classic Map, Ship, Match, Dogfight, Robot, Item, Scoreboard |
| backend | `src/server/` | the Game Server process: options, HTTP, WebSocket, Join, Join Token, player connections, Results Webhook, Health Check, Game Server Log |
| backend | `src/protocol/` | Game Message types and Display Name rules, shared with the client |
| frontend | `src/client/` | screens, Match view, Control Bindings, Settings Panel, Source Link |
| infrastructure | `package.json`, `.github/workflows/`, `maps/`, `deploy/demo-server/` | build, checks, release, bundled assets, Demo Server config |

`src/simulation/` imports nothing from `src/server/` or Node I/O, so the rules can later
be compared against XPilot Infinity without the server.

## Models

![Match domain model](diagrams/match-domain-model.svg)

Source: [`diagrams/match-domain-model.json`](diagrams/match-domain-model.json).

### Classic Map

- Fields: `name`, `width`, `height`, `edgeWrap`, `gravity`, `walls`, `bases`,
  `fuelStations`, `decor`, `itemOptions`, `skipped`.
- Invariants: loaded from an unchanged `.xp`, `.xp2`, or `.xpd` file; objects outside the
  MVP are listed in `skipped`; team and robot options are ignored.

### Ship

- Fields: `id`, `pilot` (Player or Robot), `x`, `y`, `vx`, `vy`, `heading`, `fuel`,
  `shieldOn`, `items`, `life` (`flying`, `destroyed`, `held`), `respawnAtTick`.
- Invariants: only `flying` Ships collide or are seen by others; a `held` Ship has no
  position and respawns at a base on resume.

### Match

- Fields: `tick`, `map`, `players`, `robots`, `ships`.
- Invariants: one per Game Server; Players (present plus held) ≤ Player Limit; Robots =
  max(0, Robot Target − Players).

### Player

- Fields: `playerId` (per-Join ID, `joinId` on the wire), `tokenSubject`, `displayName`,
  `kills`, `deaths`, `score`, `connection` (`present`, `held`).
- Invariants: the Display Name and token subject are the only personal data, kept in
  memory only until the Player has been in a successful Results Delivery or the process
  ends.

### Scoreboard

- Fields per entry: `id`, `name`, `robot`, `kills`, `deaths`, `score`.
- Invariants: lists Players and Robots; every destruction adds one Death; a Kill only
  when another Ship caused it; Score follows classic XPilot scoring.

## Contracts

### Game Server Options

- Inputs: `--map` (required), `--port` 8080, `--robot-target` 8, `--player-limit` 16,
  `--verification-key`, `--room-id`, `--results-webhook`, `--results-interval` 60.
- Outputs: a started Game Server and the Game URL line.
- Errors: exit 1 with one line naming the bad option or Map file.
- Owner: backend.

### Game Message protocol

- Inputs (client): Join Request `{ type: "join", protocol, name, token?, resumeKey? }`,
  Player Input `{ type: "input", seq, controls, turn? }`, `{ type: "leave" }`.
- Outputs (server): `welcome { protocol, shipId, resumeKey, map, tickRate }`, Snapshot at
  30 Hz, `scoreboard` on change.
- Errors: Join Refusal `not-admitted`, `server-full`, `invalid-name`,
  `protocol-mismatch`; close code 1008 for a malformed or out-of-order message.
- Owner: backend (the frontend consumes it from `src/protocol/`).

### Join Token

- Inputs: compact JWT, `alg: "EdDSA"`, claims `room`, `sub`, `name`, `exp`, given to the
  client in the Game URL fragment `#token=`.
- Outputs: admission with `sub` kept as the player identifier; `name` only prefills the
  name entry.
- Errors: Join Refusal `not-admitted`; the reason is logged without the token.
- Owner: backend (issuer: the Host's platform).

### Results Delivery

- Inputs: Match totals at each Results Interval and at shutdown.
- Outputs: `POST` JSON `{ room, map, sequence, sentAt, reason, players: [{ joinId,
  playerId, name, kills, deaths, score, present }] }`; 2xx is success.
- Errors: non-2xx, network error, or 5 s timeout → 3 retries (1, 2, 4 s) → drop and log
  `results.dropped`.
- Owner: backend (receiver: the Host's platform).

### Health Check

- Inputs: `GET /healthz`.
- Outputs: `200 { status: "ok", version, sourceUrl, map, players, robots, playerLimit,
  uptimeSeconds }`; `503 { status: "stopping" }` during shutdown.
- Errors: `405` for other methods.
- Owner: backend.

### Release Artifacts

- Inputs: a `v<version>` tag equal to `package.json` `version`.
- Outputs: `xpilot-arcade-<version>.tgz` (runnable with `npx`) and
  `xpilot-arcade-client-<version>.zip` on a GitHub Release linking to the tag's source.
- Errors: tag mismatch or failing checks publish nothing.
- Owner: infrastructure.

## Join flow

![Join flow](diagrams/join-flow.svg)

Admission checks run in order: Protocol Version, Resume Key, Display Name, Join Token
(only with a Verification Key), Player Limit. A matching Resume Key skips the token and
limit checks because the slot is already held. Source:
[`diagrams/join-flow.json`](diagrams/join-flow.json).

## Results Delivery flow

![Results Delivery flow](diagrams/results-delivery-flow.svg)

One delivery runs at a time and never blocks the simulation. Departed Players are
forgotten only after a successful delivery that contained them. On SIGINT or SIGTERM the
Game Server sends one `shutdown` delivery with the same retries, then exits. Source:
[`diagrams/results-delivery-flow.json`](diagrams/results-delivery-flow.json).

## Player connection lifecycle

![Player connection lifecycle](diagrams/player-connection-states.svg)

"Name entry", "Joining", and "Refused" are client screens; "Playing", "Held", and
"Removed" are Game Server states the client mirrors with its playing, reconnecting, and
disconnected screens. Held lasts 15 seconds (Reconnect Grace); the Resume Key lives in
the tab's sessionStorage, so a reload resumes and a new tab is a new Player. Source:
[`diagrams/player-connection-states.json`](diagrams/player-connection-states.json).

## Release and hosting

![Release and hosting topology](diagrams/release-and-hosting-topology.svg)

- Local: `npm start -- --map <name>` from a checkout, or the one `npx` command; plain HTTP
  on port 8080.
- Hosted (any Host, including the Demo Server): the same release tarball behind a TLS
  proxy that forwards HTTP and WebSocket upgrades; the Demo Server's provider and domain
  are open (Q-demo-host).

Source: [`diagrams/release-and-hosting-topology.json`](diagrams/release-and-hosting-topology.json).
