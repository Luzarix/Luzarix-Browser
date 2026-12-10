# A-09 — Rebase rehearsal

| | |
|---|---|
| Question | How much work is moving the Luzarix series to the next stable Chrome: conflicts per patch folder, the time to resolve them, the footprint; do the rules for hooks need a change? |
| Method | `engine/build/rebase.py`. `next` reads the newest stable Chrome for Windows (chromiumdash) and the newest ungoogled-chromium tag. `sparse` rehearses without a second full tree: the 57 upstream files the series touches are extracted from the new version's source tarball, brought to the base stage's state (the pinned ungoogled-chromium layer's hunks for these files, then domain substitution) and the series is applied; per patch: applies or not, exact / offset / fuzz / failed hunks. Checked first on the pinned version (`--verify`), then on Chrome 159. |
| Date | 2026-12-07 |
| Verdict | **go for the patch-level move**, measured twice (2026-12-07 rehearsal, 2026-12-10 real move to 159.0.8154.58); the build and engine checks on 159 are running (below). |

## The method proves itself

On the pinned 158.0.8127.107 the sparse tree rebuilt all 57 files **byte for byte equal** to the pristine copies of
the real tree (21 ungoogled-chromium patches touch them), and all 13 patches applied exactly. The rehearsal takes
0.3–1.0 min (most of it reading the 981 MB tarball) and ~0.5 GB of disk instead of a full tree.

## Chrome 159

Chrome stable for Windows is **159.0.8154.59**; ungoogled-chromium has **no 159 tag yet** (newest 158.0.8127.107-1),
so the rehearsal used Chromium 159's sources with the pinned (158) ungoogled-chromium layer — the situation the
pipeline meets whenever ungoogled-chromium lags.

| Patch folder | Patches | Conflicting | Failed hunks | Hunks with offset or fuzz |
|---|---|---|---|---|
| 00-component | 2 | 0 | 0 | 8 |
| 10-profile | 2 | 0 | 0 | 4 |
| 20-fingerprint | 6 | 2 | 3 | 23 |
| 30-network | 1 | 0 | 0 | 4 |
| 40-window | 1 | 0 | 0 | 4 |
| 70-tracer | 1 | 0 | 0 | 1 |
| **all** | **13** | **2** | **3 of 107 hunks** | **44** |

The three failed hunks:

- `20-fingerprint/identity/user-agent.patch` — `shared_worker_host.cc`: a neighbouring argument of
  `CreateSharedWorker` changed (`creator_policy_container_host_->policies()…`); `profile_network_context_service.cc`:
  a new include next to ours.
- `20-fingerprint/noise/canvas-readback.patch` — `base_rendering_context_2d.cc`: a new include next to ours.

No hook point moved: every call site and every function the series changes is still there in 159. All three are
context-only. The patches were written from **anchored edits** (exact anchor → replacement, each anchor unique in
its file); regenerated from the same anchors on the 159 base they came out in **one second** and apply cleanly. By
hand, the three hunks are a few minutes of an agent's work.

The pinned ungoogled-chromium layer itself fails on 159 in three of its patches for files we touch
(`0001-fix-building-without-safebrowsing` in `chrome_content_renderer_client.cc`, `disable-ai` in
`chrome/renderer/BUILD.gn`, the Bromite fingerprinting flags in `base_rendering_context_2d.cc`) — ungoogled-chromium's
own port, which arrives with its 159 tag.

## Footprint

13 patches, 59 upstream files, 406 changed lines (after A-06 and A-08; `ci/check.ps1` measures it on every run). The
largest hunks are the network policy (30-network) and the tracer's new Blink files; the per-surface hooks are 2–23
lines per file.

## Rules for hooks

Written to `engine/patches/README.md`: anchor hooks on lines that rarely move and stay out of include lists and
argument lists; new Blink / content API in new files; logic in the component. Proposed for the release pipeline
(§13.6, stage C): keep each patch's anchored-edit form next to it and let the pipeline regenerate a conflicting patch
from its anchors before giving the conflict to an agent.

## The real move to 159.0.8154.58 (2026-12-10)

ungoogled-chromium tagged **159.0.8154.58-1** (commit `a0d83e70`; ungoogled-chromium-windows `159.0.8154.58-1.1`,
`c1ce31f8`) while Chrome stable was already 160.0.8195.19 — the one-version lag again.

| Step | Result | Time |
|---|---|---|
| New pins, sources (tarball 981 MB, SHA-256 checked) and both ungoogled checkouts | one fix: an old checkout's read-only git packs stopped `fetch.py`; an existing checkout now fetches the new commit in place | ~3 min |
| `rebase.py sparse --to 159.0.8154.58` with the new ungoogled layer | its 21 hunks for our files all apply (their port fixed the 3 that failed with the 158 layer); ours: the same 2 patches, 3 of 107 hunks conflict | 0.3 min |
| Conflicts | the resolutions from the 2026-12-07 rehearsal (regenerated from the anchored edits) apply unchanged | ~1 min |
| `rebase.py refresh` (new) | 9 of 13 patches written again as exact diffs against the 159 base: **107 of 107 hunks exact**, no offset or fuzz; footprint unchanged (13 / 59 / 406) | 0.1 min |

Agent time for the move up to the build: **about 30 minutes**, most of it reading the tools.

## Still to do (G1)

The build of the series on 159.0.8154.58 (the 158 tree deleted first: the work root holds one version) and the
engine checks (`parity`, `surfaces_check`, `tracer_check`, input, frames, closed network, HTTP/3).
