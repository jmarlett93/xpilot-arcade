# xpilot-arcade

A modern, browser-first arcade take on **XPilot**, the classic 1991 GNU/Linux multiplayer gravity-combat game. It's rebuilt in TypeScript around the original maps, ship shapes, and robots, using [XPilot Infinity](https://github.com/kekyo/xpilot-infinity) as the reference implementation.

> Status: planning. See [product/roadmap.md](product/roadmap.md) and [product/](product/). `xpilot-arcade` is a working name, and the project will be renamed before launch.

## Approach
- **Ported core.** A TypeScript simulation ported from XPilot NG / XPilot Infinity. The first release aims for classic XPilot flight and combat but doesn't promise exact physics parity; automated parity checks against the upstream server may come later.
- **Original assets.** Classic `.xp`/`.xp2` maps, `shipshapes.txt`, robot definitions, and sounds load as-is.
- **Free-for-all first.** The first release is a drop-in Dogfight with Robots that fill the room, in a desktop browser with rebindable keys.
- **Arcade layer next.** Team modes, spectator mode, gamepad and touch controls, and short rounds are planned after that.
- **Host-anywhere.** It runs standalone (`npx`) or as a container any host can orchestrate. Hooks for Join Tokens and a Results Webhook let platforms build on top of it without forking.

## Credits
XPilot © 1991–2005 Bjørn Stabell, Ken Ronny Schouten, Bert Gijsbers, Dick Balaska, Uoti Urpala, Juha Lindström, Kristian Söderblom, Erik Andersson, and contributors. XPilot Infinity maintained by kekyo.

## License
GPL-2.0-or-later, the same as upstream XPilot. See [LICENSE](LICENSE).
