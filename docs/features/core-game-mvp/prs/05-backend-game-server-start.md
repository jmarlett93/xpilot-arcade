# Start the Game Server with one command

Status: planned

Before: the Match exists only in tests; there is no process to start.
After: `npm start -- --map ndh` validates options, loads the Map, prints `Game Server running ndh — share http://<host>:8080/`, answers `GET /healthz`, and exits 1 naming any bad option or Map file.
See it: `npm run build && npm start -- --map ndh`, then `curl localhost:8080/healthz` returns `{"status":"ok","version":…}`.
Files: planned: `src/server/main.ts`, `game-server.ts`, `game-server-options.ts`, `health-check.ts`, `game-server-log.ts`, `join-token.ts` (`loadVerificationKey` only), tests
Checks: planned: `npm run build && npm run check`

Area: backend. Depends on: Model the Match (PR-04).

## Slice of the end state

Parse the Game Server Options, load the Map, run the Match loop, and serve the client files, the WebSocket upgrade and the Health Check on one port.

Requirements: `BEHAVIOR-start-game-server` ([technical spec](../technical-spec.md)).

## Glossary rows

Game Server, Game URL, Health Check, Game Server Log, Game Server Options, Robot Target, Player Limit, Results Webhook, Results Interval, Room ID, Verification Key.

## Overview facets

- [Today → After](../architecture-overview.md#today--after)
- [Context](../architecture-overview.md#context)
- [Game Server Options](../architecture-overview.md#game-server-options)
- [Health Check](../architecture-overview.md#health-check)

## Nominal flow

```text
main: opts = parseGameServerOptions(argv) or exit 1
      map  = loadClassicMap(opts.map) or exit 1 ; log map.object-skipped per kind
      match = createMatch(map, opts) ; setInterval(stepMatch, 1000/60)   // loop never awaits I/O
      http: GET /healthz | static dist/client/ (resolved inside) | upgrade /play
      listen -> print Game URL ; log server.started
      SIGTERM -> healthz 503 -> stopGameServer -> exit 0
```
