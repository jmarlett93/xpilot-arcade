# Verify Join Tokens

Status: planned

Before: `--verification-key` loads a public key but nothing checks tokens.
After: `verifyJoinToken` accepts an `EdDSA` compact JWS with matching `room` and future `exp`, returns `{ room, sub, name, exp }`, and rejects anything else as `not-admitted` with the reason logged without the token.
See it: `node --test src/server/join-token.test.ts` shows valid, missing, wrong-signature, wrong-room, expired and `alg: none` cases.
Files: planned: `src/server/join-token.ts`, `src/server/join-token.test.ts`
Checks: planned: `npm run check`

Area: backend. Depends on: Start the Game Server with one command (PR-05).

## Slice of the end state

Accept a Join Token only when its Ed25519 signature, room and expiry check out, and never log the token.

Requirements: `CONTRACT-join-token` ([technical spec](../technical-spec.md)).

## Glossary rows

Join Token.

## Overview facets

- [Join Token](../architecture-overview.md#join-token)

## Nominal flow

```text
verifyJoinToken(jwt, key, room, now):
  [h, p, s] = split(jwt) ; header.alg == 'EdDSA' else reject
  crypto.verify(null, h.p, key, s) else reject
  claims room,sub,name,exp present ; room == room ; exp > now else reject
  -> { room, sub, name, exp }   // extra claims dropped
```
