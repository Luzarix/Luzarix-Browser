# 0021 — The download of an engine can be ended

- Status: accepted
- Date: 2026-12-27

## Context

An engine is a download of hundreds of megabytes. Programs that bring the browser as a part of their own installation
show its progress (`engine.install_progress`) and let a person cancel. `lba/1` had no way to: `engines.install` went on in
the service after the program had stopped waiting.

Two ways were considered: the installation ends when the client that asked for it leaves, or a method ends it. One
installation runs at a time and serves everybody: other clients, a profile import and the service's own update may wait
for it, so the leaving of one client says nothing about whether it is still wanted.

## Decision

`engines.cancel_install` ends the download that runs now, whoever asked for it, and answers `{cancelled}`. Whoever waits
for that installation gets `engine_unavailable` with the detail `cancelled`; a request that waits for its turn goes on.
Nothing of the download stays. An engine that has arrived is installed: unpacking takes seconds and is not ended halfway.

## Consequences

- The method is new, nothing else changes. Clients find it in the method list of `session.hello`; without it they stop
  waiting and the service finishes the download by itself.
- A cancelled update of the service's own policy comes back at its next check.
