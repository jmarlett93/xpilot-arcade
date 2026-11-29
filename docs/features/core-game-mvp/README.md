# Core game MVP

Status: planned

## Changed since v1

- Added: what a Host should know before integrating: same-named Players without tokens, the departed-Player limit, shutdown timing, and how unsupported Map objects behave (Host notes).
- Changed: Items are six fixed kinds; the decisions awaiting the human are now five, after D-005 to D-008 (End state, Decisions awaiting the human).
- Changed: the one command is `npx --yes …`; the spec has 21 named requirements (End state, Documents).
- Removed: the list of six open decisions on Map objects, Items, desync and broadband, replaced by the five remaining requests (Decisions awaiting the human).

The first playable version of the game: a Host starts a Game Server with one command on
a classic XPilot map, shares the printed link, and Players join from a desktop browser to
fly and fight each other and Robots in one continuous free-for-all Match. Hosts can
optionally require signed Join Tokens, receive Match results at a webhook, and poll a
health check. Tagged releases publish the server and the browser client, and a public
Demo Server shows the game.

Nothing is built yet; this pack is the plan awaiting the requirements approval
checkpoint.

## Systems touched

All new, in one TypeScript package (working name `xpilot-arcade`, pending the project
name):

- **Game rules** (backend): a deterministic simulation of Ships, gravity, walls, fuel,
  shots, six Item kinds, Robots, and classic scoring on unchanged Classic Map files from
  XPilot Infinity 5.4.0.
- **Game Server** (backend): one Node process that serves the browser client, a WebSocket
  for play, the Health Check, and the optional Join Token and Results Webhook hooks.
- **Browser client** (frontend): name entry, the canvas Match view with text status,
  rebindable controls, accessible menus, and a link to its exact source.
- **Build and release** (infrastructure): checks on every pull request, GitHub Releases
  from version tags, the self-hosting README, and the Demo Server.

## End state

A Host runs `npx --yes <release tarball URL> --map ndh`, sees the Game URL, and shares it.
Players open it, type a name, and are flying within seconds; Robots keep the Match full.
A dropped Player has 15 seconds to come back with their Score. If the Host configured
them, Join Tokens gate entry and Results Deliveries reach their platform every minute and
at shutdown, with retries.

## Host notes

- Without Join Tokens, Results Deliveries identify Players only by name, so two Players
  with the same name are indistinguishable to the receiver.
- With a Results Webhook, at most 256 departed Players wait for a successful delivery; the
  oldest beyond that is dropped and logged. Without a webhook, nothing is kept after a
  Player leaves.
- Shutdown with a failing webhook can take up to 27 seconds; give the supervisor at least
  30. A second stop signal exits at once.
- Logs show the webhook's scheme, host and path, so keep secrets in its query string.
- Map objects the MVP does not support (cannons, wormholes, balls, treasures) are ignored
  with one startup warning per kind; ball and treasure Maps play as plain Dogfight.

## Decisions awaiting the human

The technical spec lists five: the measurable meaning of "typical broadband", approval of
the proposed checks for PRD lines that had none, the Demo Server host, whether no-token
results must tell same-named Players apart, and the meaning of "playable" for the bundled
Maps. The project name (Q-name) stays open and blocks only final artifact names.

## Documents

- [Technical spec](technical-spec.md): behaviors and the 21 named requirements
- [Architecture overview](architecture-overview.md): end state, models, contracts, diagrams
- [Glossary](glossary.md): the naming contract
- Sequence and PR notes: written after this plan is approved; the first simulation PR is a
  time-boxed spike, and the Demo Server comes last

Product source: [`product/prds/core-game-mvp.md`](../../../product/prds/core-game-mvp.md)
(approved v4).
