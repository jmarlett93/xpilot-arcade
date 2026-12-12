# xpilot-arcade

A browser arcade take on **XPilot**, the classic 1991 GNU/Linux multiplayer gravity-combat game. The Game Server is Rust. It runs one Match on a Classic Map. The Browser client paints the latest positions and does not apply Match rules.

> Status: the Match runs from one command. Join, results delivery, and the Browser client page come later. `xpilot-arcade` is a working name.

## Start

The Host runs one command from the repository root:

```
cargo run --manifest-path server/Cargo.toml -- --classicMap server/assets/maps/teamcup.xp
```

The process prints `http://127.0.0.1:<port>/`. That URL is enough on this machine. On a home network, use the same port on the machine's address. Local play does not need a proxy.

The bundled Classic Map is Blood's Music, `server/assets/maps/teamcup.xp`.

`--robotTarget` defaults to 8. A start with no players fills eight Robot ships.

These options are accepted and stored. This command does not check a Join Token or deliver a Results Webhook:

- `--verificationKey` — Join Token for the shared URL
- `--playerLimit` — player limit
- `--resultsWebhook` — Results Webhook URL
- `--resultsInterval` — seconds between result deliveries (default 60)

Files under `client/` are served at the printed URL. A missing `client/` directory answers 404. The Join page is not part of this command.

## Credits
XPilot © 1991–2005 Bjørn Stabell, Ken Ronny Schouten, Bert Gijsbers, Dick Balaska, Uoti Urpala, Juha Lindström, Kristian Söderblom, Erik Andersson, and contributors. XPilot Infinity maintained by kekyo.

## License
GPL-2.0-or-later, the same as upstream XPilot. See [LICENSE](LICENSE).
