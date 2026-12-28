# 0023 — One release for a version

- Status: accepted
- Date: 2026-12-28

## Context

A version made four entries on the release page: the engine, a rolling release with the list of engines, the program and
a rolling release with its update file. Somebody who looks for the installer had to know which of them to open, and what
is new stood in none of them. Engines and programs also came out apart from each other, so that "which version do you
have" needed two answers.

GitHub serves a file of the release marked as the latest under an address that never changes
(`releases/latest/download/<file>`). A rolling release is not needed for that.

## Decision

- **A version is one release** `v<version>`: the installer, the engine package with its symbols when the version brings
  another engine, and `updates.json`. Another engine is always another version of the program.
- **`updates.json` serves both readers.** At its top it is the file Tauri's updater reads, which passes over members it
  does not know (its source says so, and a test of the manager holds it to that). The member `engine` holds what
  `channel.json` held, with the signed manifests themselves in place of their addresses.
- **What is signed stays signed.** Every engine manifest and the installer are signed and checked as before. A manifest
  names the address of its files under its signature, so an engine whose files move to another release is signed again.
- **A release appears whole.** It is laid on GitHub as a draft, compared with what was made, and only then shown.
- **The text of a release is its section of `CHANGELOG.md`.** What the checks found stays with the run that made them.

## Consequences

- The file map of a profile is no file of a release any more: nothing read it there, the service carries it.
- An engine that follows a new Chrome brings a new installer too.
- A mistake in the one document would stop both updates. So a release looks at it as an installed program does before
  anybody sees it.
- Version 0.1.0 asks the two old addresses and moves to the new one with its first update.
