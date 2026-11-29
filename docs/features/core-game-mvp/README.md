# Core game MVP

Status: planned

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

- **Game rules** (backend): a deterministic simulation of Ships, gravity, walls, shots,
  Items, Robots, and classic scoring on unchanged Classic Map files from XPilot Infinity
  5.4.0.
- **Game Server** (backend): one Node process that serves the browser client, a WebSocket
  for play, the Health Check, and the optional Join Token and Results Webhook hooks.
- **Browser client** (frontend): name entry, the canvas Match view with text status,
  rebindable controls, accessible menus, and a link to its exact source.
- **Build and release** (infrastructure): checks on every pull request, GitHub Releases
  from version tags, the self-hosting README, and the Demo Server.

## End state

A Host runs `npx <release tarball URL> --map ndh`, sees the Game URL, and shares it.
Players open it, type a name, and are flying within seconds; Robots keep the Match full.
A dropped Player has 15 seconds to come back with their Score. If the Host configured
them, Join Tokens gate entry and Results Deliveries reach their platform every minute and
at shutdown, with retries.

## Decisions awaiting the human

The technical spec lists six: which Map objects and Items the MVP supports, the
measurable meanings of "no desync" and "typical broadband", the Demo Server host, and the
proposed checks for PRD lines that had none. The project name (Q-name) stays open and
blocks only final artifact names.

## Documents

- [Technical spec](technical-spec.md): behaviors and the 26 named requirements
- [Architecture overview](architecture-overview.md): end state, models, contracts, diagrams
- [Glossary](glossary.md): the naming contract
- Sequence and PR notes: written after this plan is approved

Product source: [`product/prds/core-game-mvp.md`](../../../product/prds/core-game-mvp.md)
(approved v4).
