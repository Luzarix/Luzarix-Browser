# Performance: targets, bench, regression rule

Performance is a requirement, not a wish. The targets below are acceptance criteria; the feasibility spikes confirm
or correct them once, after that they only change by an ADR.

## Targets

| What | Target | How it is measured | Owner |
|---|---|---|---|
| Lag behind stable Chrome | new version ≤ 7 days; security fixes ≤ 3 days | release log of the version pipeline | WU-B9-06 |
| Profile memory, `pooled`, one tab: `about:blank` / typical site | ≤ 90 MB / ≤ 250 MB on top of the shared host | bench, private working set | WU-B9-02 |
| Profile memory, `isolated` | ≤ 180 MB / ≤ 350 MB | bench | WU-B9-02 |
| Concurrent profiles | 100 (typical site) on a 32 GB PC without paging | bench | WU-B9-02 |
| Profile start until `about:blank` is ready | ≤ 400 ms warm (`pooled`), ≤ 1.2 s cold | bench | WU-B9-02 |
| Frame to a local client | ≤ 16 ms through a GPU texture; ≤ 25 ms through the ring | frame timestamps | WU-B4-04 |
| Input: API call to the event in the page | ≤ 4 ms (p95) | test page, `event.timeStamp` | WU-B4-06 |
| Tracer: interactive elements of a typical page | ≤ 50 ms (p95) | bench | WU-B5-01 |
| Profile transfer | export and import of a typical profile ≤ 5 s; site data equal byte for byte; continuity digest without differences; the test session keeps its sign-in | export → import pair test, session test | WU-B1-11 |
| Network leaks | 0 connections of engine processes around the gateway; 0 system DNS calls | socket audit ([`network.md`](network.md)) | WU-B3-09 |
| Fingerprint checks | CreepJS without "lies"; BrowserScan 100 %; Pixelscan "consistent"; sannysoft-style page all green; fingerprint.com visitor id stable per profile and different between profiles | detection suite | WU-B9-05 |
| Parity of `offscreen` and `visible` | 0 differences in the signal set | parity check | WU-B4-01 |
| Reliability | 24 h × 50 profiles: service memory growth ≤ 5 %; 1000 start/stop cycles without orphan processes | long run, failure tests | WU-B9-01 |
| Idle | service < 0.5 % CPU and < 40 MB | bench | WU-B9-02 |

## Bench

`tests/perf/` measures memory per profile (private working set of every process of a host, per profile), start
times, frame and input latency, tracer time, idle CPU, and the throughput of the gateway, the frame ring and the
validator (`service/benches/`, criterion).

- Runs on one reference machine with nothing else running; its description (CPU, memory, GPU, OS build, power plan)
  is stored with the results.
- Every measurement is repeated (at least 10 runs; latencies as p50 / p95 over at least 1000 events) after one
  warm-up run.
- Results are JSON, one file per engine version and service version (`tests/perf/results/<engine>-<service>.json`),
  kept in the repository, so every change has a baseline.

## Regression rule

A change that makes any bench measurement worse by **more than 5 %** against the previous baseline on the same
machine blocks the change (or the release). Exceptions need an ADR that names the measurement, the new value and the
reason. Improvements become the new baseline.
