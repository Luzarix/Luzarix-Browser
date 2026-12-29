# 0004 — Process model: `isolated` by default, `pooled` as an option

- Status: accepted
- Date: 2026-12-06

## Context

Two process models are possible: `isolated` (a browser process per profile) and `pooled` (up to N profiles in one
browser process). Measured on a reference computer ([report](../reports/process-model.md)): isolated 153–160 MB per
profile on a blank page and 203–206 MB on a typical stand-in page (targets ≤ 180 / ≤ 350 MB); pooled 60–82 / 96–131 MB
per added profile (≤ 90 / ≤ 250 MB). A renderer crash stops one profile in both models; in a pooled host a GPU process
crash makes every profile lose its WebGL context at the same moment and a browser crash ends all of them. Several things
are process-wide today: the screen and window mode, the data key source, the GPU process and its shader caches, the
network process.

## Decision

- **`isolated` is the default.** It meets the memory and start [targets](../performance.md), keeps every fingerprint-
  and crash-relevant resource per profile (GPU process, shader caches, screen, data key, network process), and needs no
  per-context plumbing for what is process-wide.
- **`pooled` is an option for mass runs, N ≤ 8 per host**, enabled only when its prerequisites exist: per-context
  screen, per-context data key through the profile's cookie encryptor, per-profile shader cache folders,
  profile folders outside the host's user data folder. Profiles of a pooled host share one GPU process and its crash
  fate; the manager says so where the option is chosen.
- The service starts engines with `--do-not-de-elevate` (an elevated start would otherwise relaunch through the
  shell and lose the `lbc/1` environment).

## Consequences

- 100 typical profiles take about 20 GB in `isolated` on a 32 GB PC (without paging for the stand-in page; heavy real
  sites push towards the pooled option).
- What `pooled` still needs is listed in the report; nothing in `isolated` waits for it.
- The `lbc/1` host model keeps "one or more contexts per host"; an isolated host simply has one.
