# Show the Source Link

Status: planned

Before: the client does not say where its source is.
After: name entry and the Settings Panel show "Source (GPL-2.0-or-later)" linking to `<repo>/tree/v<version>` in a release build (or the repository with "development build"), and a "License" link.
See it: open the Game URL: the name-entry footer shows the two links; Settings shows them too.
Files: planned: `src/client/source-link.ts`, two call sites, `e2e/source-link.spec.ts`
Checks: planned: `npm run e2e`

Area: frontend. Depends on: Send Player Input from rebindable keys (PR-14).

## Slice of the end state

Link the client to the exact source and license of the build it runs, on name entry and in the Settings Panel.

Requirements: `BEHAVIOR-show-source-link` ([technical spec](../technical-spec.md)).

## Glossary rows

Source Link.

## Overview facets

- None owned; this PR implements behavior the overview already describes.

## Nominal flow

```text
renderSourceLink(info: SourceInfo):
  release ? `${repo}/tree/v${version}` : repo + ' (development build)'
  + 'License' link
```
