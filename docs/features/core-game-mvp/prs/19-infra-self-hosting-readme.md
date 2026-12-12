# Document self-hosting in the README

Status: planned

## Changed since v1

- Changed: the timed 10-minute run uses the `v0.0.1-rc.1` prerelease, which includes every game PR; no second tag (Checks)

Before: the README describes the project and says "Status: planning".
After: the README has "Run a Game Server", the Map list, the options table matching `--help`, "Join Tokens", "Results Webhook", "Health Check" and credits.
See it: a person who has never seen the repository follows only the README and is playing in under 10 minutes.
Files: planned: `README.md`, one test comparing its options table with `--help`
Checks: planned: `npm run check`; one timed human run on the `v0.0.1-rc.1` prerelease

Area: infrastructure. Depends on: Deliver Match results to the Results Webhook (PR-08), Publish Release Artifacts from a tag (PR-18).

## Slice of the end state

Tell a new Host how to start a Game Server, choose a Map, and use Join Tokens, the Results Webhook and the Health Check.

Requirements: `BEHAVIOR-document-self-hosting` ([technical spec](../technical-spec.md)).

## Glossary rows

None with a module or wire name (Host has no surface; this PR is where Hosts read about it).

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
README: Run a Game Server -> Maps -> Options (== --help) -> Join Tokens (Node signing example)
        -> Results Webhook (payload, retry, cap, shutdown) -> Health Check -> Credits, License
```

## Local and hosted configuration

Documents local (`npm start`) and hosted (`npx --yes <tarball URL>`, TLS proxy, 30 s supervisor stop timeout, Health Check) setup; changes no configuration.
