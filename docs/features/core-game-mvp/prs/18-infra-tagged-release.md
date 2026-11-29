# Publish Release Artifacts from a tag

Status: planned

Before: changes are checked, but nothing is ever published.
After: pushing `v0.0.1-rc.1` checks the tag equals `package.json` `version`, runs all checks, builds the client with `release: true`, and attaches both artifacts to a GitHub Release; `npx --yes <tgz URL> --map ndh` prints the Game URL.
See it: the GitHub Release `v0.0.1-rc.1` lists both files; `npx --yes <tgz URL> --map ndh` on a clean Node 24 machine prints the Game URL.
Files: planned: `.github/workflows/release.yml`, `package.json` `files` and `version`
Checks: planned: local `npm pack` dry run; hosted release run on an approved rc tag

Area: infrastructure. Depends on: Start the Game Server with one command (PR-05), Show the Source Link (PR-17).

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
  gh release create tag tgz zip --notes 'Source: <repo>/tree/<tag>'
```

## Local and hosted configuration

Hosted: workflow on `push` of `v*` tags with permission `contents: write` only. Local: `npm pack --dry-run`. Pushing the rc tag is a separate human approval (it creates a public GitHub Release).
