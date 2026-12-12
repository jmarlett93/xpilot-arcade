# Run the Demo Server

Status: planned

## Changed since v1

- Changed: Simulate Ship flight (PR-09) and Steer Robots to fly and fight (PR-11) are now ancestors through PR-18 (Depends on)
- Added: the hosted deployment is an outward action needing its own approval (configuration)

Before: the game runs only where a Host starts it; there is no public address.
After: a public HTTPS address serves a tagged release behind a TLS proxy with a 30 s stop timeout and Health Check monitoring, and the 30-minute load check passes.
See it: open the public Demo Server address and play for 5 minutes.
Files: planned: `deploy/demo-server/` (proxy config, service unit, `README.md`), `scripts/load-check.ts`
Checks: planned: `npm run check` locally; load check against the Demo Server

Area: infrastructure. Depends on: Publish Release Artifacts from a tag (PR-18), which itself waits for every game PR, including Ship flight (PR-09) and Robots (PR-11).

Blocked: waits for the Demo Server host decision (Q-demo-host).

## Slice of the end state

Run a tagged release publicly behind a TLS proxy and prove with a load check that it holds 8 Players plus Robots for 30 minutes without desync.

Requirements: `BEHAVIOR-run-demo-server` ([technical spec](../technical-spec.md)).

## Glossary rows

Demo Server.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
load-check: 8 x WebSocket join -> random PlayerInput -> track Snapshot gaps, disconnects, bytes
  30 min ; read match.tick-lag from the Game Server Log -> pass/fail + bytes per Player
```

## Local and hosted configuration

Hosted: provider, DNS name, certificate, TLS proxy forwarding HTTP and WebSocket upgrades, supervisor stop timeout ≥ 30 s, Health Check monitor, all per Q-demo-host. The hosted deployment (DNS name, certificate, public address) needs the human's explicit approval once Q-demo-host is answered. Local: `scripts/load-check.ts` against `npm start`.
