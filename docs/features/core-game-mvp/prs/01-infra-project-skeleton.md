# Create the project skeleton with checks and bundled Maps

Status: planned

Before: the repository holds only product documents, a README and the GPL license; there is nothing to build or test.
After: `npm ci`, `npm run build`, `npm run check` and `npm run e2e` run locally and on every pull request; the 12 Classic Maps and `robots.txt` sit unchanged in `maps/` with their sources.
See it: open a pull request; the checks workflow runs build, check and e2e and passes.
Files: planned: `package.json`, `package-lock.json`, `tsconfig.json`, `playwright.config.ts`, `scripts/build-client.mjs`, `.github/workflows/checks.yml`, `maps/*` (12 Maps, `robots.txt`, `SOURCES.md`), one placeholder test
Checks: planned: `npm run build && npm run check && npm run e2e` locally, then the hosted checks workflow

Area: infrastructure. Depends on: none.

## Slice of the end state

Give every later PR a TypeScript package, build, test runner, CI workflow and the unchanged Classic Map files to check against.

Requirements: `BEHAVIOR-build-and-check-project` ([technical spec](../technical-spec.md)).

## Glossary rows

None (no glossary row has a module here); exports no TypeScript symbols.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
npm run build  -> tsc (src -> dist) ; build-client (esbuild src/client/main.ts if present, else log 'no client entry yet')
npm run check  -> tsc --noEmit ; node --test 'src/**/*.test.ts' ; node --test 'dist/**/*.test.js'
npm run e2e    -> playwright test (passes with no specs until PR-13)
CI on pull_request -> npm ci ; build ; check ; playwright install chromium ; e2e
```

## Local and hosted configuration

Local: Node 24 LTS, `npm ci`, `npx playwright install chromium`. Hosted: the checks workflow on `pull_request` with read-only permissions; F-9 (Actions can run) is read on the first hosted run.
