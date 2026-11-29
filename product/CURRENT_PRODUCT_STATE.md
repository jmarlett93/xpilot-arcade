# Current Product State

> This document describes the product as it exists today. Proposed behavior
> belongs in a product PRD, not here.

## Product summary

Planning only. `xpilot-arcade` (working name, to be renamed) is a public,
GPL-2.0-or-later repository for a browser-first arcade remake of XPilot. No
game code, build, or hosted service exists yet.

## Current capabilities

None. The repository holds a README, the GPL-2.0 license, and product context under
`product/`.

## Current users and roles

None yet. Personas are confirmed as Player and Host; see `PERSONAS.md`.

## Current constraints and known gaps

### Licensing (decided)

This is an engineering reading of the GPL, not legal advice. Get a short review from an
open-source licensing lawyer before taking payment.

- All code and assets derived from XPilot are GPL-2.0-or-later, matching upstream.
  Upstream copyright notices and credits stay. Derived code can't be relicensed.
- The license stays GPL-2.0-or-later, not AGPL. Server-side changes don't have to be
  published, though we plan to publish them anyway.
- Charging for hosting and for team or company features is permitted. Anyone else may
  also host the game.
- Outside contributions arrive under the GPL. No CLA is needed while paid features live
  in separate private code.

### Boundary with any hosted product (decided)

- The Game Server runs as its own process. A Host's private services control it over
  network interfaces and never import its code.
- Deployed builds come only from tagged releases of this repository, so the running
  source is always identifiable.
- The browser client is distributed to Players, so its exact source is public and the
  client links to it.
- Join Token and results formats are integration contracts. The Game Server implements
  the open side, and a Host's platform may be under any license.
- This repository contains no product branding or paid-feature logic, only hooks any
  Host can configure (Join Token verification, Results Webhook, later spectator access).
- Private hosted-product plans are not tracked in this public repository.

### Other

- The reference implementation is XPilot Infinity 5.4.0
  (https://github.com/kekyo/xpilot-infinity, GPL-2.0-or-later), active as of October
  2026, with a WASM browser client and a WebSocket server already shipped.
- Original assets (maps, ship shapes, robot definitions, textures, sounds) are GPL files
  in the upstream tree.
- The project name is not chosen. The released name gets its own brand ("<Name>, based
  on XPilot") and a trademark check, and must not be confused with the unrelated
  xPilot flight-sim client.

## Source documents

- [`sources/`](sources/): upstream research, implementation options, netcode notes
- [`roadmap.md`](roadmap.md), [`log.md`](log.md), [`prds/`](prds/)
