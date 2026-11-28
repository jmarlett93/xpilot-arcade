# Product Spec: Core game MVP

## Changed in this draft

- Added: FR-webhook-retry and AC-webhook-retry (Functional requirements, Acceptance criteria).
- Changed: FR-results names a Host-set interval with a 60-second default and keeps departed Players until a delivery succeeds (Functional requirements); the unreachable-webhook path describes the retry behavior (Primary journey); AC-results-sent uses the default interval (Acceptance criteria); Q-results-interval and Q-webhook-retry are resolved (Risks and open questions).
- Removed: none.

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

- A Demo Server holds 8 Players plus Robots for a 30-minute run without desync.
- A Host who has never seen the repository can start a Game Server and join it from a browser in under 10 minutes using only the README.

## User stories

1. A Player opens a Host's game URL, enters a name, and is flying in a running Match within 30 seconds.
2. A Player fights Robots and other Players on a Classic Map.
3. A Host starts a Game Server with one command, picks a Classic Map, and shares the URL.
4. A Host turns on Join Token checks and a Results Webhook so their platform can admit Players and receive Match scores.

## Primary journey

1. The Host runs one command naming a Classic Map. The Game Server starts and prints its URL.
2. The Host shares the URL.
3. A Player opens it, enters a name, and selects Join.
4. The Player's Ship spawns into the running Dogfight Match with Robots and other Players.
5. The Player flies, fights, collects Items, dies, and respawns. The scoreboard updates. The Match runs continuously; scores accumulate until the Player leaves or the Game Server stops.
6. The Player leaves. Their Ship is removed. Robots top up the Match.

Alternate and failure paths:
- **Join Token required, missing or invalid:** the Player sees a clear "not admitted" message and doesn't join.
- **Game Server full:** the Player sees a "server full" message.
- **Connection drops briefly:** the Ship and score are held for 15 seconds. Reconnecting within that time resumes them. After 15 seconds the Player is removed and joining again starts fresh.
- **Results Webhook unreachable:** the Match continues. Each delivery is retried 3 times with backoff and then dropped with a logged error. The next delivery carries full current totals.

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
- **FR-physics:** Ships thrust and turn, and Map gravity, walls, shots, and explosions affect them.
- **FR-robots:** The Game Server fills the Match with Robots up to a Host-set count. A Robot leaves when a Player joins and the count is exceeded.
- **FR-items:** Items appear on the Map per its settings, and picking one up changes the Ship as in classic XPilot.
- **FR-maps:** The Host can name any bundled Classic Map at start. A Map that fails to load stops startup with an error that names the file.
- **FR-start:** One documented command starts the Game Server and prints the URL to share.
- **FR-join-token:** When the Host configures a verification key, joins without a valid, unexpired Join Token are refused with a visible message.
- **FR-results:** When the Host configures a Results Webhook, the Game Server sends the running Match's results (Players, kills, deaths, score) on a Host-set interval (default 60 seconds) and once more on shutdown. Each delivery carries cumulative totals. A Player who left stays in deliveries until one containing them succeeds.
- **FR-webhook-retry:** A failed delivery is retried 3 times with backoff, then dropped, and an error naming the webhook and the failure appears in the Game Server log.
- **FR-capacity:** The Host sets a Player limit. Joins beyond it are refused with "server full."
- **FR-leave:** A Player who selects Leave is removed from the Match at once.
- **FR-reconnect:** A Player whose connection drops keeps their Ship and score for 15 seconds. Reconnecting from the same browser within that time resumes them. After that, the Player is removed.
- **FR-rebind:** The Player can rebind every control in a settings panel. Bindings are remembered in that browser. Classic XPilot keys are the defaults.
- **FR-release:** Each tagged release publishes a Game Server artifact and browser client bundle, with a link to the exact source.
- **FR-source-link:** The browser client shows a link to its source and license.

## UX and accessibility requirements

- The controls reference is visible from the settings panel (see FR-rebind).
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

- **Q-parity-success:** Resolved (D-2.1). The Demo Server measure is 8 Players plus Robots, 30 minutes, no desync.
- **Q-match-length:** Resolved (D-2.2). The Match is continuous.
- **Q-reconnect:** Resolved (D-2.3). 15-second grace, score kept.
- **Q-controls:** Resolved (D-2.4). Rebindable, remembered in the browser.
- **Q-results-interval:** Resolved (D-3.1). Host-set, default 60 seconds, plus on shutdown.
- **Q-webhook-retry:** Resolved (D-3.2). 3 retries with backoff, then dropped and logged.
- **Q-name:** What is the project name? It blocks release artifact names, not product behavior.
- **Risk:** README and PLAN promise faithful classic physics, but this PRD neither requires nor verifies it (D-1.3, D-2.1). Physics may drift from classic XPilot, and the README claim may need softening.

## Acceptance criteria

- **AC-join-30s:** From opening the URL, a Player is flying in a running Match within 30 seconds on a typical broadband connection.
- **AC-dogfight-score:** When one Ship destroys another, the scoreboard updates the kill and the death for both within one second.
- **AC-robots-fill:** With a Robot target of N and fewer than N Players, the Match holds N Ships. When a Player joins, a Robot leaves.
- **AC-maps-load:** Each bundled Classic Map starts a playable Match. A broken map stops startup with an error that names it.
- **AC-start-one-command:** On a clean machine, following the README, the documented single command starts a Game Server whose URL is playable.
- **AC-token-refused:** With a key configured, a join with a missing, invalid, or expired Join Token is refused with a visible message.
- **AC-results-sent:** With a Results Webhook configured, a delivery with every current and recently departed Player's stats arrives every 60 seconds by default, or at the Host-set interval, and once more on Game Server shutdown.
- **AC-reconnect:** When a Player's connection drops and returns within 15 seconds, the same Ship and score resume. After 15 seconds, the Ship is gone and rejoining starts at zero.
- **AC-rebind:** A Player rebinds thrust to a new key, reloads the page, and thrust still uses the new key.
- **AC-webhook-retry:** With the webhook down, the Game Server log shows 3 retries and then one error for that delivery. When the webhook recovers, the next delivery has correct cumulative totals, including Players who left during the outage.
- **AC-server-full:** At the Player limit, another join is refused with "server full."
- **AC-demo-load:** A Demo Server holds 8 Players plus Robots for 30 minutes without desync.
- **AC-selfhost-10min:** A Host new to the repository goes from README to playing in their own browser in under 10 minutes.
- **AC-source-link:** The browser client links to the source of the exact release it runs.

## Definition of done

- Every acceptance criterion passes and has a recorded check.
- A tagged release publishes the Game Server and browser client artifacts.
- The README documents start, map choice, Join Token, and Results Webhook options.
- A Demo Server is publicly running a tagged release.
