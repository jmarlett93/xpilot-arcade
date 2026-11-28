# Product log

Append-only. One entry per approved PRD and per finished run, written by the distill
step (`skills/orchestrate-feature/references/distill.md`). Never edit an earlier entry;
a correction is a new entry that names the one it corrects.

`D-` and `Q-` IDs are scoped to their feature slug. Outside that PRD, cite them as
`<feature-slug> D-<id>`.

List entries with `grep "^## \[" product/log.md`.

## [2026-11-28] prd-approved | core-game-mvp v3 @ 5906936

Approval: "approve core-game-mvp v3 @ 5906936" (product/prds/core-game-mvp.md v3 @ 5906936)

Decisions:
- D-1.1 Shape is user journeys; candidate stories 1–4 accepted as written → User stories, Primary journey
- D-1.2 Personas are Player and Host only → PERSONAS.md, Users and context
- D-1.3 Drop the Contributor story and its CI parity requirement against the reference XPilot server entirely → User stories, Out of scope
- D-1.4 MVP mode is free-for-all Dogfight with Robots and Items → In scope, Out of scope, FR-dogfight
- D-1.5 Success is both a Demo Server (8 Players + Robots, 30 minutes, no desync) and a 10-minute self-host from the README → Desired outcome
- D-2.1 "Physics feel like original XPilot" is not an MVP criterion → User stories (story 2), FR-physics, Desired outcome
- D-2.2 The Dogfight Match is continuous → Primary journey, FR-results, AC-results-sent
- D-2.3 A dropped connection keeps the Ship and score for 15 seconds → Primary journey, FR-reconnect, AC-reconnect
- D-2.4 Controls are rebindable, remembered in the browser, with classic keys as defaults → FR-rebind, AC-rebind
- D-3.1 Results go to the Results Webhook at a Host-set interval (default 60 seconds) and on shutdown, as cumulative totals → FR-results, AC-results-sent
- D-3.2 A failed webhook delivery is retried 3 times with backoff, then dropped and logged; departed Players stay in deliveries until one succeeds → FR-webhook-retry, AC-webhook-retry

Removed:
- Story "A Contributor changes simulation code, and CI reports whether it still matches the reference XPilot server" (D-1.3)
- CI parity suite requirement and the "parity suite passes in CI" success clause (D-1.3)
- Q-physics-check (D-2.1)

Open:
- Q-name Project name (blocks product behavior: no)
- Risk: README promises faithful classic physics, but the PRD neither requires nor verifies it (D-1.3, D-2.1)

Evidence: product/prds/core-game-mvp.md@5906936

## [2026-11-28] prd-approved | core-game-mvp v4 @ 032b18a

Approval: "approve core-game-mvp v4 @ 032b18a" (product/prds/core-game-mvp.md v4 @ 032b18a)

Decisions:
- D-4.1 docs/PLAN.md removed; its decisions moved to CURRENT_PRODUCT_STATE.md and its research to product/sources/ → Constraints and dependencies, Risks and open questions (references only; no product behavior changed)

Open:
- Q-name Project name (blocks product behavior: no)
- Risk: README promises faithful classic physics verified by parity tests, but the PRD neither requires nor verifies it (D-1.3, D-2.1)

Evidence: product/prds/core-game-mvp.md@032b18a, supersedes the v3 entry above
