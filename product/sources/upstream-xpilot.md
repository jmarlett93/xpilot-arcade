# Upstream XPilot: state and history

Researched 2026-11-28 from xpilot.org, SourceForge, GitHub, and the cloned sources of
`ksoderbl/xpilot` (Classic) and `kekyo/xpilot-infinity` (5.4.0).

## Lines and status

| Line | Where | Status | License |
| --- | --- | --- | --- |
| XPilot Classic 4.5.5 | https://sourceforge.net/projects/xpilotgame, mirror https://github.com/ksoderbl/xpilot | Last release Jan 2010; the mirror has CMake fixes (Apr 2026) | GPL-2.0-or-later |
| XPilot NG 4.7.x | https://xpilot.sourceforge.net | Dormant upstream; added polygon maps (`.xp2`), better collisions, auth | GPL-2.0-or-later |
| XPilot Infinity (renamed NG) | https://github.com/kekyo/xpilot-infinity | Active: 5.2–5.4 shipped Oct 2026. SDL3 client, WASM browser client (WebGL 2), WebSocket listener, `npx xpilot-infinity` Node+WASM server | GPL-2.0-or-later |
| BloodsPilot | https://sourceforge.net/projects/bloodspilot | Historic fork; maintains the Python metaserver (meta2.xpilot.org) | GPL |
| WPilot | https://github.com/jfd/wpilot | Old HTML5/node proof of concept; not a physics-faithful port | MIT |
| XPilot-AI | http://www.xpilot-ai.org | Library for external bot controllers; used in academic research (GA, DCNN controllers on GitHub) | — |

xpilot.org is a stale 2010 site, and the original metaserver (meta.xpilot.org) is
retired. Community traffic is minimal. XPilot Infinity is the one live codebase, and it
already runs in a browser.

## Assets in the upstream tree (GPL, under `lib/`)

- Maps: about 23 classic `.xp` maps (Blood's Music, New Dark Hell, Dodgers, Teamball,
  Tourmination, …). Infinity adds `.xp2` polygon maps.
- `shipshapes.txt` (vector ship hulls), `robots.txt` (190 lines, named robots such as
  Mad Max, Kryten, Marvin), `suibots.txt`.
- `textures/*.ppm`, `sound/*.wav`, bitmap fonts.
- Gameplay in `src/server/`: `update.c` (per-frame integration), `collision.c`,
  `walls.c`, `shot.c`, `item.c`, `laser.c`, `asteroid.c`, `cannon.c`, `robot.c` +
  `robotdef.c` (about 2.7k lines of robot AI).
- Default server frame rate: Classic 14 FPS, NG/Infinity 60 FPS (`framesPerSecond` in
  `cmdline.c`).

## Humans or robots?

Both, but human multiplayer was the point. XPilot (Bjørn Stabell and Ken Ronny
Schouten, University of Tromsø, 1991–92) is a client/server internet game. Servers were
listed on a global metaserver, and a worldwide rating network ranked human pilots.

Servers also ship built-in robots (`robot.c`, the "default" robot type originally by
Maurice Abraham, tuned by `minRobots`/`maxRobots`). They fill empty servers and leave
as humans join. NG/Infinity add "suibots". Separately, XPilot-AI let researchers write
external bot controllers, which led to a 2010 "Robots Cup" and later GA and
deep-learning bots.
