# Product Spec: Core game MVP

## Changed in this draft

- Added: every section (first draft).
- Changed: none.
- Removed: Story "A Contributor changes simulation code, and CI reports whether it still matches the reference XPilot server" and its CI parity requirement (decision D-1.3); the "parity suite passes in CI" clause from the Demo Server success measure (follows from D-1.3, to confirm as Q-parity-success).

## Terms

Player, Host, Game Server, Ship, Robot, Match, Dogfight, Classic Map, Item, Join Token, Results Webhook, Demo Server. See [`../GLOSSARY.md`](../GLOSSARY.md).

## Problem

XPilot is a classic multiplayer gravity-combat game. Its original line has been dormant since 2010. The one active line, XPilot Infinity, keeps 1990s C code and a classic client UI that are hard to evolve into an arcade game. There's no modern, easy-to-host, browser-first version a Player can join from a link and a Host can run or integrate with one command.

## Today

- Planning only: no game code, build, or hosted service exists.
- License is GPL-2.0-or-later. The reference implementation is XPilot Infinity 5.4.0.
- Original maps, ship shapes, robots, and sounds are available as GPL files upstream.
- See [`../CURRENT_PRODUCT_STATE.md`](../CURRENT_PRODUCT_STATE.md).

## Users and context

- **Player** (primary): joins from a shared URL in a desktop browser with keyboard and mouse.
- **Host** (primary): runs a Game Server for friends or as part of a platform.

## Desired outcome and success measures

- A Demo Server holds 8 Players plus Robots for a 30-minute Session without desync.
- A Host who has never seen the repository can start a Game Server and join it from a browser in under 10 minutes using only the README.

## User stories

1. A Player opens a Host's game URL, enters a name, and is flying in a running Match within 30 seconds.
2. A Player fights Robots and other Players on a Classic Map, with physics that feel like original XPilot.
3. A Host starts a Game Server with one command, picks a Classic Map, and shares the URL.
4. A Host turns on Join Token checks and a Results Webhook so their platform can admit Players and receive Match scores.

## Primary journey

1. The Host runs one command naming a Classic Map. The Game Server starts and prints its URL.
2. The Host shares the URL.
3. A Player opens it, enters a name, and selects Join.
4. The Player's Ship spawns into the running Dogfight Match with Robots and other Players.
5. The Player flies, fights, collects Items, dies, and respawns. The scoreboard updates.
6. The Player leaves. Their Ship is removed. Robots top up the Match.

Alternate and failure paths:
- **Join Token required, missing or invalid:** the Player sees a clear "not admitted" message and doesn't join.
- **Game Server full:** the Player sees a "server full" message.
- **Connection drops briefly:** the Player rejoins the same Ship within a grace period (Q-reconnect).
- **Results Webhook unreachable:** the Match continues. Results delivery is retried (Q-webhook-retry).

## In scope

- Dogfight mode with Players and Robots, including Items.
- Classic Maps loaded unchanged.
- A browser client for desktop keyboard and mouse.
- A one-command Game Server start with map choice.
- Host options: Join Token verification and Results Webhook.
- Published, versioned release artifacts (Game Server and browser client) built from tagged releases.

## Out of scope

- Team, ball/treasure, and race modes (see `arcade-ruleset` and later).
- Spectator mode, gamepad and touch controls, arcade rule changes (`arcade-ruleset`).
- Player accounts, persistent rankings, and leaderboards across Matches.
- Any part of the private hosted product: party orchestration, billing, team leaderboards, spectator events.
- A CI parity suite against the reference XPilot server (D-1.3).
- Map or ship editors. Metaserver listing.
- Mobile browsers.

## Functional requirements

- **FR-join:** Opening the Game Server URL shows a name entry and Join. Joining places the Player's Ship in the running Match.
- **FR-dogfight:** Every Ship can damage every other Ship. Kills and deaths update the Match scoreboard.
- **FR-physics:** Ships thrust, turn, and are affected by Map gravity, walls, shots, and explosions, using the classic XPilot default rules and constants.
- **FR-robots:** The Game Server fills the Match with Robots up to a Host-set count. A Robot leaves when a Player joins and the count is exceeded.
- **FR-items:** Items appear on the Map per its settings, and picking one up changes the Ship as in classic XPilot.
- **FR-maps:** The Host can name any bundled Classic Map at start. A Map that fails to load stops startup with an error that names the file.
- **FR-start:** One documented command starts the Game Server and prints the URL to share.
- **FR-join-token:** When the Host configures a verification key, joins without a valid, unexpired Join Token are refused with a visible message.
- **FR-results:** When the Host configures a Results Webhook, the Game Server sends each finished Match's results (Players, kills, deaths, score) to it.
- **FR-capacity:** The Host sets a Player limit. Joins beyond it are refused with "server full."
- **FR-leave:** A Player who closes the tab or selects Leave is removed from the Match.
- **FR-release:** Each tagged release publishes a Game Server artifact and browser client bundle, with a link to the exact source.
- **FR-source-link:** The browser client shows a link to its source and license.

## UX and accessibility requirements

- Default controls follow classic XPilot keys and are rebindable (Q-controls).
- Non-canvas UI (name entry, errors, menus) is keyboard-operable and screen-reader labeled, with WCAG 2.2 AA contrast.
- Essential state (score, fuel, shield, death/respawn) is shown as text as well as graphics.
- The game avoids rapid full-screen flashing.

## Data, permissions, and operational requirements

- The Game Server stores no personal data beyond the display name for the Match's duration.
- A Join Token carries only what admission needs (Match or room, player identifier, display name, expiry).
- Results sent to a Results Webhook contain only display names, identifiers from the Join Token, and Match stats.
- The Game Server exposes a health check a Host's orchestrator can poll.

## Constraints and dependencies

- GPL-2.0-or-later for all code and assets derived from XPilot. Upstream credits are kept (PLAN §4).
- Original assets come from XPilot / XPilot Infinity 5.4.0 unchanged.
- No product branding or paid-feature logic in this repository (PLAN §3 boundary rules).
- The project name is pending and blocks release artifact naming (Q-name).

## Risks and open questions

- **Q-parity-success:** With the CI parity suite out of scope, is the Demo Server success measure just "8 Players + Robots, 30 minutes, no desync"?
- **Q-physics-check:** With no parity suite, how do we accept "feels like original XPilot" (e.g. side-by-side playtest by XPilot veterans)?
- **Q-reconnect:** How long is the grace period for rejoining after a dropped connection?
- **Q-webhook-retry:** How many retries for an unreachable Results Webhook, and what happens after they fail?
- **Q-controls:** Must key rebinding be in the MVP, or are fixed classic keys enough?
- **Q-match-length:** Is a Dogfight Match continuous, or timed with results sent at the end?
- **Q-name:** What is the project name? It blocks release artifact names.
- **Risk:** without automated parity checks, physics may drift from classic XPilot unnoticed.

## Acceptance criteria

- **AC-join-30s:** From opening the URL, a Player is flying in a running Match within 30 seconds on a typical broadband connection.
- **AC-dogfight-score:** When one Ship destroys another, the scoreboard updates the kill and the death for both within one second.
- **AC-robots-fill:** With a Robot target of N and fewer than N Players, the Match holds N Ships. When a Player joins, a Robot leaves.
- **AC-maps-load:** Each bundled Classic Map starts a playable Match. A broken map stops startup with an error that names it.
- **AC-start-one-command:** On a clean machine, following the README, the documented single command starts a Game Server whose URL is playable.
- **AC-token-refused:** With a key configured, a join with a missing, invalid, or expired Join Token is refused with a visible message.
- **AC-results-sent:** With a Results Webhook configured, each finished Match sends one results delivery with every participating Player's stats.
- **AC-server-full:** At the Player limit, another join is refused with "server full."
- **AC-demo-load:** A Demo Server holds 8 Players plus Robots for 30 minutes without desync.
- **AC-selfhost-10min:** A Host new to the repository goes from README to playing in their own browser in under 10 minutes.
- **AC-source-link:** The browser client links to the source of the exact release it runs.

## Definition of done

- Every acceptance criterion passes and has a recorded check.
- A tagged release publishes the Game Server and browser client artifacts.
- The README documents start, map choice, Join Token, and Results Webhook options.
- A Demo Server is publicly running a tagged release.
