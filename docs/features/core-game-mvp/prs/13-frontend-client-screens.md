# Show the join and connection screens

Status: planned

Before: the Game Server serves an empty `dist/client/`; a browser sees nothing.
After: opening the Game URL shows name entry (prefilled from a token), Join shows "Joining…" then the playing screen, refusals show as text, and a drop shows "Reconnecting…" then "Disconnected" with a Join button.
See it: `npm run build && npm start -- --map ndh`, open http://localhost:8080/, type a name, Join; reload within 15 s and you resume.
Files: planned: `src/client/main.ts`, `index.html`, screen modules, `e2e/` specs and a Game Server fixture
Checks: planned: `npm run build && npm run e2e`

Area: frontend. Depends on: Admit and reconnect Players over Game Messages (PR-07).

## Slice of the end state

Give the browser client its name entry, joining, playing, refused, reconnecting and disconnected screens, driven only by Game Messages and socket events.

Requirements: `STATE-client-screen` ([technical spec](../technical-spec.md)).

## Glossary rows

None; client-internal modules only.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
load: name = token?.name ?? '' ; strip #token via history.replaceState ; show NameEntry
Join -> sendJoinRequest -> Joining
 welcome -> Playing (store resumeKey) | refused -> NameEntry + alert text
 close unexpected -> Reconnecting (retry every 2 s, up to 15 s) -> Playing | Disconnected
 leave or Disconnected -> clear resumeKey
```
