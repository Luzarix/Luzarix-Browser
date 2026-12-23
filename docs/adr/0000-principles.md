# 0000 — Principles of Luzarix Browser

- Status: accepted
- Date: 2026-12-03

## Context

Luzarix Browser is an open-source anti-detect browser: a Chromium fork with engine-level fingerprint emulation, a
per-user service that owns profiles, a local API for automation and embedding, a CLI, client libraries and a desktop
manager. Most of the work is done by AI agents, so the rules are written down once and checked by machines where
possible.

## Decision

1. **Engine: a Chromium fork** on ungoogled-chromium, kept as a patch series over a pinned Chromium tag. Our code lives
   in the component `src/luzarix/`; files of Chromium get short hooks only (about 20 lines per place), so a new Chrome
   version (every two weeks) is adopted quickly. Open patches of other projects are imported only under a compatible
   licence (BSD-3-Clause), with attribution and a test.
2. **Full emulation, not spoofing.** One device model per profile (`lbp/1`) is delivered to the engine through the
   profile's browser context; every surface is produced by the API's own C++ implementation, the same in every frame,
   worker and HTTP header. No JavaScript injection. The claimed browser version always equals the engine's version.
   A validator checks the model's consistency before a start.
3. **One service, every program a client.** The service `lbd` owns profiles, proxies and engine versions; the API
   `lba/1` (JSON-RPC 2.0 lines over a named pipe or a Unix socket; a WebSocket only when the user enables it) serves
   the manager, `lbctl`, the client libraries, the MCP server and third-party applications alike. API first: contract
   and schema, then the CLI, then the manager.
4. **Contracts before code.** `lba/1`, the engine control `lbc/1`, the profile `lbp/1`, the page model `lbt/1`, the
   frame ring, the transfer file `lbx/1`, the engine release manifest. A contract changes only by a new version and an
   ADR. Schemas are generated from the Rust types and never edited by hand.
5. **No CDP for control, no headless.** The service drives the engine over its own channel; CDP is opt-in per profile
   and hardened. Background work uses an offscreen window host with the same code path as a visible window; a parity
   check proves it for every engine version.
6. **The network is closed by default.** The engine opens sockets only to the service's gateway (TCP and UDP through
   SOCKS5 with a per-profile token); it never resolves names itself; an unreachable proxy is an error, never a direct
   connection.
7. **Profiles travel without losses.** A profile moves to another user as one encrypted `.lbprofile` file; everything
   a site can see or binds a session to is carried byte for byte; only what the browser itself treats as disposable
   (HTTP cache, code and GPU caches, logs) is left out, and even that is carried in the "exact copy" mode.
8. **Small modules.** One file — one responsibility (about 250 lines per file, 50 per function); dependencies only go
   down the ranks of `service/code-rules.toml`; extension points are traits and registries, so new code is a new
   file, not an edit of someone else's; OS-specific code only in the platform layer. `ci/check_code_rules.py`
   enforces it.
9. **No leaks of any kind**: network, data between profiles, automation traces, memory, processes. Every resource has
   an owner that releases it; long-running and start/stop tests are part of the gates.
10. **Performance is a requirement**: a regression above 5 % on the bench blocks a change.
11. **Free builds.** The engine is built by free GitHub Actions runners of the public repository as a chain of jobs;
    build time does not matter, cost does.
12. **Windows first, macOS last; no Linux.** The architecture is ready for macOS from the start (platform layer,
    capabilities instead of OS checks).
13. **Licences.** Our code Apache-2.0; Chromium patches BSD-3-Clause; no GPL or AGPL code linked; MPL projects as
    ideas only; dependencies pinned and checked by `ci/check_licences.py`. Nothing is shipped that we may not distribute
    (proprietary fonts, Widevine); the user may add their own.
14. **Scope.** A tool: isolated profiles with coherent fingerprints, private networking, automation. Users follow the
    rules of the sites they use and the law. No real people's fingerprints collected without consent, no bought or
    leaked datasets.

## Consequences

Every work unit names the contract it implements, the checks that prove it and the rows of `docs/conflicts.md` it must
keep passing. Decisions above are not reopened inside a work unit; a change needs a new ADR.
