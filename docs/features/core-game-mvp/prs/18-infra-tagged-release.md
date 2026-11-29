# Publish Release Artifacts from a tag

Status: planned

## Changed since v1

- Changed: depends on the game's leaves (PR-08, PR-11, PR-12, PR-14, PR-15, PR-16), so `v0.0.1-rc.1` is a playable build (Depends on)
- Added: the tag is pushed after this PR merges, by the orchestrator, under its own approval; rc tags make a prerelease (Before/After, Nominal flow, configuration)

Before: changes are checked, but nothing is ever published.
After: once this PR merges, the orchestrator pushes `v0.0.1-rc.1` from the merge commit (separate approval); the workflow checks the tag equals `package.json` `version`, runs all checks, builds the client with `release: true`, and attaches both artifacts to a GitHub prerelease; `npx --yes <tgz URL> --map ndh` prints the Game URL.
See it: the GitHub Release `v0.0.1-rc.1` lists both files; `npx --yes <tgz URL> --map ndh` on a clean Node 24 machine prints the Game URL.
Files: planned: `.github/workflows/release.yml`, `package.json` `files` and `version`
Checks: planned: local `npm pack` dry run; hosted release run on an approved rc tag

Area: infrastructure. Depends on: Deliver Match results to the Results Webhook (PR-08), Steer Robots to fly and fight (PR-11), Spawn and apply Items (PR-12), Send Player Input from rebindable keys and show the Source Link (PR-14), Render the Match view (PR-15), Make menus keyboard and screen-reader accessible (PR-16).

## Slice of the end state

Turn a pushed `v<version>` tag into a GitHub Release carrying the Game Server tarball and the client zip, each pointing at the tag's source.

Requirements: `BEHAVIOR-publish-tagged-release` ([technical spec](../technical-spec.md)).

## Glossary rows

Release Artifact.

## Overview facets

- [Release Artifacts](../architecture-overview.md#release-artifacts)
- [Release and hosting](../architecture-overview.md#release-and-hosting)

## Nominal flow

```text
on push tag v*: tag == 'v'+package.version else fail
  npm ci ; build ; check ; e2e ; build client release=true
  npm pack -> tgz ; zip dist/client -> client zip
  gh release create tag tgz zip --notes 'Source: <repo>/tree/<tag>' [--prerelease if tag has '-']
```

## Local and hosted configuration

Hosted: workflow on `push` of `v*` tags with permission `contents: write` only. Local: `npm pack --dry-run`. The orchestrator pushes `v0.0.1-rc.1` from the merge commit on `feat/core-game-mvp`, only after the human's approval naming tag, commit and actor; it creates a public GitHub prerelease. Deleting a failed tag or release is a second approval. Artifacts carry the placeholder name `xpilot-arcade` unless Q-name is answered before this PR builds. This PR is complete only when checks 1–3 pass on rc.1.
