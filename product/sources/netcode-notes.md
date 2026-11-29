# Netcode and hosting notes

Notes from 2026-11-28 planning. Input for technical specs, not product requirements.

- **Tick.** Server-authoritative at a fixed tick. Classic defaults to 14 FPS and
  NG/Infinity to 60. Arcade target: 60 Hz simulation, snapshots at 30 Hz.
- **Input and state.** The client sends input bitfields per tick, and the server
  broadcasts delta snapshots. The client predicts its own Ship and interpolates others
  about 100 ms behind.
- **Spectators (later).** Read-only snapshot subscribers with a free camera and player
  follow. A Host can fan snapshots out through a relay without loading the simulation.
- **Rooms.** One Game Server process per room. A Host's orchestrator owns lifecycle
  (start, health, drain, stop). Robots top up rooms to N Ships.
- **Auth.** The Host issues a short-lived signed Join Token, and the Game Server
  verifies it with a configured public key. No accounts in the game.
- **Integration shapes (illustrative).** Join Token in:
  `{roomId, playerId, teamId, displayName, exp}`. Results out:
  `{roomId, matchId, scores[], teams[]}`.
