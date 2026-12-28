# 0024 — A start waits for its engine

- Status: accepted
- Date: 2026-12-28

## Context

The program is installed without an engine; the service fetches it, some 200 MB. A profile started before it had
arrived failed with `engine_unavailable`, the download began a minute after the service, and only
`engine.install_progress` told of it: a client that connected later knew nothing.

A client could wait and start the profile itself. Then each of them (the manager, `lbctl`, scripts, the MCP server)
would need the same loop, and a profile would not open when its client had gone.

## Decision

- Without any engine, `profiles.start` answers `starting` as always and the profile carries `waiting_for`: `engine`.
  The service fetches the engine, one installation for all, and the start goes on by itself.
- `waiting_for` is an optional field next to the status, not a new status: clients that know five of them keep working
  and see a start that takes longer.
- When the engine does not come, the waiting profiles are `stopped` with the reason: nothing ran, so nothing crashed.
- `engines.install_state` and the event of the same content say where the installation stands, whoever asked for it.
- The service fetches a missing engine as soon as it starts, unless the update policy is not `auto`.

A start fails at once, as before, when there is nothing to wait for: no release channel, the `dev` engine, a version
that is not installed while no installation runs.

## Consequences

- The methods, the event and the field are new, nothing else changes.
- A client that waits for `running` with a short limit of its own may give up during a first download. It can read
  `waiting_for` and wait longer.
