# Deliver Match results to the Results Webhook

Status: planned

Before: `--results-webhook` and `--results-interval` parse, but nothing is ever sent and removed Players are simply dropped.
After: with a Results Webhook, a delivery goes out every interval and once on shutdown, retries 3 times then logs `results.dropped`, keeps at most 256 departed Players, and logs the webhook as scheme, host and path only.
See it: start with `--results-webhook http://localhost:9999/hook --results-interval 10` and a local stub; a JSON body arrives every 10 s and once on Ctrl-C.
Files: planned: `src/server/results-outbox.ts`, `src/server/results-delivery.ts`, shutdown wiring in `game-server.ts`, tests
Checks: planned: `npm run build && npm run check`

Area: backend. Depends on: Admit and reconnect Players over Game Messages (PR-07).

## Slice of the end state

Send cumulative Player results to the Host's Results Webhook every Results Interval and once on shutdown, with retries, a bounded departed list and redacted logs.

Requirements: `STATE-results-outbox` ([technical spec](../technical-spec.md)).

## Glossary rows

Results Outbox, Results Delivery, Delivery Retry.

## Overview facets

- [Results Delivery](../architecture-overview.md#results-delivery)
- [Results Delivery flow](../architecture-overview.md#results-delivery-flow)

## Nominal flow

```text
every interval: if !inFlight -> send(build(present + departed))
send: try, then retry after 1,2,4 s (5 s timeout each); log results.retry ; final fail -> results.dropped
  success -> departed -= players in that delivery
removed Player: webhook ? departed.push (drop oldest > 256, log) : discard
SIGTERM: abort inFlight -> send shutdown delivery -> exit 0 ; 2nd signal -> exit 1 now
```
