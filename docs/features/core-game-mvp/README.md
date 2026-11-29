# Core game MVP

Status: planned

## Changed since v3

- Changed: the pack now awaits the PR sequence approval checkpoint; the requirements checkpoint passed (lede)
- Changed: the sequence has 19 pull requests; the PR-14 note now also covers the Source Link (Documents)
- Removed: the link to Show the Source Link, merged into PR-14 (Documents)
- Removed: four decisions the requirements approval (HR-003) resolved: typical broadband (D-009), proposed checks (D-010), same-named Players without tokens (D-011), meaning of "playable" (D-012) (Decisions awaiting the human)

The first playable version of the game: a Host starts a Game Server with one command on
a classic XPilot map, shares the printed link, and Players join from a desktop browser to
fly and fight each other and Robots in one continuous free-for-all Match. Hosts can
optionally require signed Join Tokens, receive Match results at a webhook, and poll a
health check. Tagged releases publish the server and the browser client, and a public
Demo Server shows the game.

Nothing is built yet; this pack is the plan awaiting the PR sequence approval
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

- The Demo Server host (Q-demo-host): provider, domain and who pays. It blocks only the
  Demo Server.
- The project name (Q-name): artifacts use the placeholder `xpilot-arcade` unless it is
  answered before the first release tag.
- Approval to push the first release tag `v0.0.1-rc.1`, asked separately after the
  release PR merges.

## Documents

- [Technical spec](technical-spec.md): behaviors and the 21 named requirements
- [Architecture overview](architecture-overview.md): end state, models, contracts, diagrams
- [Glossary](glossary.md): the naming contract
- [Sequence](sequence.md): the 19 pull requests, their order and dependency graph
- PR notes:
  - [Create the project skeleton with checks and bundled Maps](prs/01-infra-project-skeleton.md)
  - [Spike Ship flight on the ndh Map](prs/02-backend-ship-flight-spike.md)
  - [Load the bundled Classic Maps](prs/03-backend-classic-maps.md)
  - [Model the Match](prs/04-backend-match-model.md)
  - [Start the Game Server with one command](prs/05-backend-game-server-start.md)
  - [Verify Join Tokens](prs/06-backend-join-tokens.md)
  - [Admit and reconnect Players over Game Messages](prs/07-backend-join-and-reconnect.md)
  - [Deliver Match results to the Results Webhook](prs/08-backend-results-outbox.md)
  - [Simulate Ship flight](prs/09-backend-ship-flight.md)
  - [Resolve Dogfight Kills and Respawns](prs/10-backend-dogfight-scoring.md)
  - [Steer Robots to fly and fight](prs/11-backend-robots.md)
  - [Spawn and apply Items](prs/12-backend-items.md)
  - [Show the join and connection screens](prs/13-frontend-client-screens.md)
  - [Send Player Input from rebindable keys and show the Source Link](prs/14-frontend-player-input.md)
  - [Render the Match view](prs/15-frontend-match-view.md)
  - [Make menus keyboard and screen-reader accessible](prs/16-frontend-accessible-menus.md)
  - [Publish Release Artifacts from a tag](prs/18-infra-tagged-release.md)
  - [Document self-hosting in the README](prs/19-infra-self-hosting-readme.md)
  - [Run the Demo Server](prs/20-infra-demo-server.md)

Product source: [`product/prds/core-game-mvp.md`](../../../product/prds/core-game-mvp.md)
(approved v4).
