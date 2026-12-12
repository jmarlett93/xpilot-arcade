# Admit and reconnect Players over Game Messages

Status: planned

Before: the Game Server starts and accepts the `/play` upgrade, but closes every socket; no one can Join.
After: a Join Request is checked for Protocol Version, Resume Key, Display Name, Join Token and Player Limit, then gets `welcome` and 30 Hz Snapshots, or one Join Refusal; a drop holds the Player 15 s and a Resume Key resumes them.
See it: run the server with `--verification-key`; the Node test client joins, receives `welcome` and Snapshots, drops, and resumes at 14 s with its Score.
Files: planned: `src/protocol/game-message.ts`, `src/protocol/display-name.ts`, `src/server/join.ts`, `src/server/player-connection.ts`, wiring in `game-server.ts`, integration tests
Checks: planned: `npm run build && npm run check`

Area: backend. Depends on: Verify Join Tokens (PR-06).

## Slice of the end state

Let a browser Join over `/play` with the Game Message protocol, admit or refuse it in the fixed order, stream Snapshots and Scoreboards, and hold a dropped Player for the Reconnect Grace.

Requirements: `CONTRACT-game-message`, `BEHAVIOR-admit-players`, `STATE-player-connection` ([technical spec](../technical-spec.md)).

## Glossary rows

Game Message, Protocol Version, Join Request, Join Refusal, Welcome, Player Input, Display Name, Join, Leave, Reconnect Grace, Resume Key.

## Overview facets

- [Game Message protocol](../architecture-overview.md#game-message-protocol)
- [Join flow](../architecture-overview.md#join-flow)
- [Player connection lifecycle](../architecture-overview.md#player-connection-lifecycle)

## Nominal flow

```text
on socket: first message must be JoinRequest within 10 s else close 1008
admitPlayer(req): protocol? -> resumeKey of held Player? (resume, skip token+limit)
  -> validateDisplayName -> verifyJoinToken (if key) -> limit -> addPlayer + spawn -> sendWelcome
on close without leave: holdPlayer ; after 15 s expireHeldPlayer -> player.removed
every 2 ticks: buildSnapshot per Player ; on Scoreboard change (<= 2/s): scoreboard
```
