# Terms: Core game MVP

Status: planned

The naming contract for this feature. One row per term that crosses a boundary:
anything exported, published, configured, or sent on the wire. Private helpers stay out.
The technical spec owns shapes; this file owns names, meanings, and surfaces.

Surface conventions (planning, greenfield): TypeScript modules are kebab-case files named
after the term under `src/simulation/` (pure game rules), `src/server/` (Game Server
process), `src/protocol/` (types shared by server and browser client), and `src/client/`
(browser client). Models are PascalCase types, functions are verb-first camelCase, wire
fields are camelCase JSON, command-line options are kebab-case flags. The package and
binary name `xpilot-arcade` is a placeholder until Q-name is answered.

| Term | Meaning | Kind | Owner | Model | Functions | Module | Wire name | Status | Alias of |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Player | A person controlling a Ship from a desktop browser. | actor | backend | `Player` | `addPlayer`, `removePlayer` | `src/simulation/match.ts` | Scoreboard entry with `robot: false` | new | |
| Host | A person or platform that runs a Game Server and may configure admission and results hooks. | actor | infrastructure | — | — | — | — | new | |
| Game Server | The open-source process that runs the Match on one Map and serves the browser client. | module | backend | `GameServer` | `startGameServer`, `stopGameServer` | `src/server/game-server.ts` | binary `xpilot-arcade` (placeholder, Q-name) | new | |
| Ship | The vessel a Player or Robot flies. | model | backend | `Ship` | `stepShip`, `destroyShip`, `respawnShip` | `src/simulation/ship.ts` | `ships[]` and `self` in Snapshot | new | |
| Robot | A computer-controlled Ship run by the Game Server, based on classic XPilot robots. | model | backend | `Robot` | `topUpRobots`, `steerRobot` | `src/simulation/robot.ts` | Scoreboard entry with `robot: true` | new | |
| Match | The continuous round of play on a Game Server, with a Scoreboard. One per Game Server process (D-004). | model | backend | `Match` | `createMatch`, `stepMatch` | `src/simulation/match.ts` | `tick` in Snapshot | new | |
| Dogfight | Free-for-all mode in which every Ship can damage every other Ship. | behavior | backend | — | `resolveDogfightHits` | `src/simulation/dogfight.ts` | — | new | |
| Classic Map | An original XPilot or XPilot Infinity map file, loaded unchanged, that a Match runs on. | model | backend | `ClassicMap` | `loadClassicMap`, `parseXpMap`, `parseXp2Map`, `unpackXpdMap` | `src/simulation/classic-map.ts` | `--map`; `map` in welcome message | new | Map |
| Item | A Map pickup that changes a Ship's equipment or fuel. | model | backend | `Item`, `ItemKind` | `spawnItems`, `pickUpItem` | `src/simulation/item.ts` | `items[]` in Snapshot; kinds use classic names (`fuel`, `wideangle`, …) | new | |
| Join Token | A short-lived signed credential, issued by a Host's platform, that admits a Player and carries only admission data. | contract | backend | `JoinTokenClaims` | `verifyJoinToken` | `src/server/join-token.ts` | `#token=` in the Game URL; `token` in Join Request; claims `room`, `sub`, `name`, `exp` | new | |
| Results Webhook | The Host-configured URL the Game Server sends Match results to. | config | backend | `ResultsWebhook` | `startResultsWebhook`, `stopResultsWebhook` | `src/server/results-webhook.ts` | `--results-webhook` | new | |
| Demo Server | The public Game Server run from a tagged release to show the game. | module | infrastructure | — | — | `deploy/demo-server/` | — | new | |
| Display Name | The name a Player shows in the Match. The only personal data kept, and only while the Match runs. | model | backend | `DisplayName` | `validateDisplayName` | `src/protocol/display-name.ts` | `name` | new | |
| Join | Entering the running Match from the Game URL, which spawns the Player's Ship. | behavior | backend | — | `admitPlayer` | `src/server/join.ts` | `join` message type | new | |
| Leave | A Player's explicit exit, which removes them from the Match at once. | behavior | backend | — | `leaveMatch` | `src/server/player-connection.ts` | `leave` message type | new | |
| Respawn | A destroyed Ship returning to play while the Player's Score is kept. | behavior | backend | — | `respawnShip` | `src/simulation/ship.ts` | `respawnInMs` in Snapshot `self` | new | |
| Scoreboard | The Match's visible list of Players and Robots with Kills, Deaths and Score. | model | backend | `Scoreboard`, `ScoreboardEntry` | `buildScoreboard`, `renderScoreboard` | `src/simulation/scoreboard.ts`, `src/client/scoreboard-view.ts` | `scoreboard` message type | new | |
| Score | A Player's or Robot's cumulative standing in the Match, computed with classic XPilot scoring (D-004). | model | backend | `ScoreboardEntry.score` | `scoreKill` | `src/simulation/scoreboard.ts` | `score` | new | |
| Kill | A Ship destroying another Ship, credited to the attacker. | behavior | backend | `ScoreboardEntry.kills` | `recordKill` | `src/simulation/scoreboard.ts` | `kills` | new | |
| Death | A Ship being destroyed, counted against its pilot, including Robot kills and wall crashes (D-004). | behavior | backend | `ScoreboardEntry.deaths` | `recordDeath` | `src/simulation/scoreboard.ts` | `deaths` | new | |
| Robot Target | The Host-set total number of Ships; Robots fill the slots Players don't take (D-001). | config | backend | `GameServerOptions.robotTarget` | `topUpRobots` | `src/server/game-server-options.ts` | `--robot-target` | new | Host-set count |
| Player Limit | The Host-set maximum number of Players; joins beyond it are refused with "server full". | config | backend | `GameServerOptions.playerLimit` | `admitPlayer` | `src/server/game-server-options.ts` | `--player-limit`; refusal reason `server-full` | new | |
| Verification Key | The Host-configured key that turns on Join Token checks. | config | backend | `GameServerOptions.verificationKey` | `loadVerificationKey` | `src/server/join-token.ts` | `--verification-key` | new | |
| Results Delivery | One send of cumulative Match results to the Results Webhook, made at the interval and once on shutdown. | contract | backend | `ResultsDelivery` | `buildResultsDelivery`, `sendResultsDelivery` | `src/server/results-delivery.ts` | HTTP POST JSON body (fields in the technical spec) | new | |
| Results Interval | The Host-set time between Results Deliveries, defaulting to 60 seconds. | config | backend | `GameServerOptions.resultsIntervalSeconds` | — | `src/server/game-server-options.ts` | `--results-interval` | new | |
| Delivery Retry | Retrying a failed Results Delivery 3 times with backoff before dropping it and logging an error. | behavior | backend | — | `sendResultsDelivery` | `src/server/results-delivery.ts` | log events `results.retry`, `results.dropped` | new | |
| Reconnect Grace | The 15-second window in which a dropped Player can resume their Ship and Score. | behavior | backend | — | `holdPlayer`, `resumePlayer`, `expireHeldPlayer` | `src/server/player-connection.ts` | — | new | |
| Control Binding | The key assigned to a control, remembered in that browser; classic XPilot keys are the defaults. | model | frontend | `ControlBinding`, `Control` | `loadControlBindings`, `saveControlBindings`, `rebindControl` | `src/client/control-binding.ts` | localStorage key `controlBindings.v1` | new | |
| Settings Panel | The client panel for rebinding controls that shows the controls reference. | module | frontend | — | `openSettingsPanel` | `src/client/settings-panel.ts` | — | new | |
| Game URL | The address the Game Server prints at start and Players open to join. | contract | backend | — | `formatGameUrl` | `src/server/game-server.ts` | `http://<host>:<port>/`, optional `#token=` | new | server URL |
| Health Check | The Game Server status a Host's orchestrator can poll. | contract | backend | `HealthStatus` | `handleHealthCheck` | `src/server/health-check.ts` | `GET /healthz` | new | |
| Release Artifact | A Game Server artifact or browser client bundle published from a tagged release with a link to its exact source. | contract | infrastructure | — | — | `.github/workflows/release.yml` | `xpilot-arcade-<version>.tgz`, `xpilot-arcade-client-<version>.zip` (placeholder name, Q-name) | new | |
| Source Link | The client's link to its exact release source and license. | behavior | frontend | `SourceInfo` | `renderSourceLink` | `src/client/source-link.ts` | `sourceUrl`, `version` in Health Check and the client build | new | |
| Game Server Log | The Host-visible Game Server output where delivery errors appear. | contract | backend | — | `logEvent` | `src/server/game-server-log.ts` | line `<time> <LEVEL> <event> key=value…`; events listed in the technical spec | new | |
| Game Server Options | The command-line options a Host starts the Game Server with. | config | backend | `GameServerOptions` | `parseGameServerOptions` | `src/server/game-server-options.ts` | `--map`, `--port`, `--robot-target`, `--player-limit`, `--verification-key`, `--room-id`, `--results-webhook`, `--results-interval` | new | |
| Room ID | The Host-set identifier of this Game Server's Match; a Join Token must name it, and Results Deliveries carry it. | config | backend | `GameServerOptions.roomId` | — | `src/server/game-server-options.ts` | `--room-id`; claim `room`; delivery field `room` | new | |
| Game Message | One JSON message on the WebSocket between the browser client and the Game Server. | contract | backend | `ClientMessage`, `ServerMessage` | `encodeGameMessage`, `decodeGameMessage` | `src/protocol/game-message.ts` | WebSocket path `/play`; field `type` | new | |
| Protocol Version | The integer the browser client and Game Server compare so a mismatched client is refused. | contract | backend | `PROTOCOL_VERSION` | — | `src/protocol/game-message.ts` | `protocol` | new | |
| Join Request | The Game Message a client sends to Join or resume. | contract | backend | `JoinRequest` | `sendJoinRequest`, `admitPlayer` | `src/protocol/game-message.ts` | `type: "join"` | new | |
| Join Refusal | The Game Message that tells a client why it was not admitted. | contract | backend | `JoinRefusal` | `refuseJoin` | `src/protocol/game-message.ts` | `type: "refused"`; reasons `not-admitted`, `server-full`, `invalid-name`, `protocol-mismatch` | new | |
| Player Input | The Game Message carrying which controls a Player holds. | contract | backend | `PlayerInput` | `sendPlayerInput`, `applyPlayerInput` | `src/protocol/game-message.ts` | `type: "input"` | new | |
| Snapshot | The Game Message carrying the visible Match state for one Player at one tick. | contract | backend | `Snapshot` | `buildSnapshot`, `applySnapshot` | `src/protocol/game-message.ts` | `type: "snapshot"` | new | |
| Resume Key | The secret the Game Server gives a Player at Join so the same browser tab can resume within the Reconnect Grace. | contract | backend | `ResumeKey` | `issueResumeKey`, `resumePlayer` | `src/server/player-connection.ts` | `resumeKey`; sessionStorage key `resumeKey` | new | |

Rules:

- Discovery adds `existing` rows from exported symbols in scope before anything new is named.
- PRD review adds `new` rows with meaning only; planning fills the surfaces.
- Each requirement, packet, and PR note names the rows it uses.
- A rename edits the row and records the old name in Alias of. A meaning change is a scope change.
- Function names are verb-first sentences. Model names are nouns. Modules are named after the term.
- Terms shared across features are promoted to `product/GLOSSARY.md` at final report.

Planning changes to PRD-review rows (no meaning change in scope):

- Robot Target, Score, Death: "open" wording replaced by the decisions that closed them (D-001, D-004).
- Match: adds "one per Game Server process" from D-004.
- Scoreboard: owner moved from frontend to backend, because the Game Server computes it; the client view is `src/client/scoreboard-view.ts`. Meaning now names Robots, which D-004 puts on the Scoreboard.
- Player, Host, Display Name, Join, Leave: owner filled.
