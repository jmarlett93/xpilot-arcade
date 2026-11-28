# Product Glossary

Use these terms consistently in product documents and acceptance criteria.
Prefer one canonical term for each concept.

| Term | Meaning | Avoid / related terms |
| --- | --- | --- |
| Player | A person controlling a Ship from a browser. See `PERSONAS.md`. | user, pilot (in product text) |
| Host | A person or platform running a Game Server. See `PERSONAS.md`. | admin, operator |
| Game Server | The open-source server process that runs Matches on one Map and serves the browser client. | backend, realtime service |
| Ship | The vessel a Player or Robot flies. | craft |
| Robot | A computer-controlled Ship run by the Game Server, based on classic XPilot robots. | bot, AI (in product text) |
| Match | One timed or ongoing round of play on a Game Server, with a scoreboard. | game, round, session |
| Dogfight | Free-for-all mode in which every Ship fights every other Ship. | FFA, deathmatch |
| Map | The playfield a Match runs on. In the MVP, always a Classic Map. | level, arena |
| Classic Map | A map file from the original XPilot or XPilot Infinity distribution, loaded unchanged. | level, arena |
| Item | A pickup that appears on the Map and changes a Ship's equipment or fuel. | power-up |
| Join Token | A short-lived signed credential a Host's platform issues so a Player may join. | ticket, JWT (in product text) |
| Results Webhook | The Host-configured URL the Game Server sends Match results to. | callback |
| Demo Server | A public Game Server we run to show the game. | showcase |
