# xpilot-arcade

A modern, browser-first arcade take on **XPilot**, the classic 1991 GNU/Linux multiplayer gravity-combat game. It keeps the original physics, maps, ship shapes, and robots, rebuilt in TypeScript and checked frame by frame against the real XPilot server.

> Status: planning. See [product/roadmap.md](product/roadmap.md) and [product/](product/). `xpilot-arcade` is a working name, and the project will be renamed before launch.

## Approach
- **Faithful core.** A deterministic TypeScript simulation ported from XPilot NG / [XPilot Infinity](https://github.com/kekyo/xpilot-infinity), verified against the upstream C server with golden-trace parity tests.
- **Original assets.** Classic `.xp`/`.xp2` maps, `shipshapes.txt`, robot definitions, and sounds load as-is.
- **Arcade layer.** Short rounds, drop-in play, bots that fill rooms, and gamepad and touch controls, behind a `ruleset` flag so `classic` stays comparable.
- **Host-anywhere.** It runs standalone (`npx`) or as a container any host can orchestrate. Generic hooks for auth tokens, results webhooks, and spectators let platforms build on top of it without forking.

## Credits
XPilot © 1991–2005 Bjørn Stabell, Ken Ronny Schouten, Bert Gijsbers, Dick Balaska, Uoti Urpala, Juha Lindström, Kristian Söderblom, Erik Andersson, and contributors. XPilot Infinity maintained by kekyo.

## License
GPL-2.0-or-later, the same as upstream XPilot. See [LICENSE](LICENSE).
