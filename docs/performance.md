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
| Reliability | 70 dense minutes with 120 profiles, up to 20 at once: service memory growth ≤ 5 %, no crash, none changed; 100 start/stop cycles without orphan processes ([ADR 0020](adr/0020-a-dense-hour-instead-of-a-day.md)) | long run, failure tests | WU-B9-01 |
| Idle | service < 0.5 % CPU and < 40 MB (the GeoIP database, 130 MB, leaves the memory a minute after its last use) | bench | WU-B9-02 |

## Bench

`tools/bench/bench.py` runs an own service with five profiles on pages it serves itself and measures the start of a
profile (its first one, which also looks up where its route comes out, apart from the later ones), the memory of a
profile (private working set of every process of its engine, from one system snapshot), the latency of input, frames and
the tracer, and what the service takes when idle, before and after the profiles. Memory is taken on Chrome's new tab,
with which a profile starts, at `about:blank` and at a site; the new tab has no target, as it holds more than many a
site in its first half minute. The targets are those of `isolated`, the process model in use. The throughput of the
gateway, the frame ring and the validator is measured apart (`service/benches/`, criterion).

```
python tools/bench/bench.py --out <folder> --hidden <folder>/bench.log --lbd <lbd.exe> --engine-exe <chrome.exe>
                            [--before <an earlier bench.json>]
```

- Everything runs on a hidden desktop; the data folder and the endpoint are the run's own.
- Runs on one reference machine with nothing else running: figures of a busy computer mean nothing.
- The result is `bench.json`: the engine version, the figures, the targets, and what missed them or became worse.

## Long run

`tools/bench/soak.py` keeps many profiles browsing (`--hours 1.17 --profiles 120 --at-once 20 --restart-seconds 10
--pause-seconds 3` before a release): pages, second tabs, the tracer, and all the time one profile stops and another
starts, the one that has rested longest. A profile that comes back must find its data at the site and look like the same
computer as the first time. A sample a minute goes to `samples.jsonl`; at the end `soak.json` says how much the service
and the engines grew (last tenth of the run against the first, after ten minutes of warm-up), how many profiles crashed
or came back changed, how many different computers the profiles look like, how long a profile took to stop and to start
(usually and at the worst), and whether an engine process stayed behind. It ends early when less than 10 % of the
computer's memory is free.

`--pause-seconds` sets the pace: with 0.5 the profiles open three or four pages a second between them, which keeps the
computer busy; with 5 about one, as twenty people would, and the computer stays usable.

A run may be broken off: a file named `stop` in its folder ends it within a minute (exit code 2), and a power cut ends it
at once. The same command with `--go-on` continues it with the same profiles for the rest of its hours. They must be
recognised then, too, and growth is judged for every part of an hour or more by itself, as each has a service of its own.

## Failures

`tools/bench/failures.py` breaks something under a profile and checks that it works again with its data (options as above;
`--only tab,proxy`, `--cycles 1000`):

| Case | What happens | What must be true |
|---|---|---|
| `tab`, `graphics`, `network` | the page's, the graphics or the network process is ended | the profile keeps running; the page loads again with its data |
| `engine` | the whole engine is ended | the service starts it again, the tabs are back, no process is left |
| `service` | `lbd` is ended | its engines end with it; after its start the profile is `stopped` and starts with its data |
| `shutdown`, `session` | the service is asked to end; the user signs out or restarts the computer | what a page stored a moment before is there after the next start; no process is left |
| `files` | `profile.json`, `state.json` and `secrets.bin` are full of zeros, as after a power cut | the versions before them take their place |
| `proxy` | the proxy goes away and comes back | pages fail with `navigation_failed`, nothing goes around the proxy, then it works again |
| `cycles` | a profile starts and stops many times | no process is left |

## Regression rule

A change that makes any bench measurement worse by **more than 5 %** against the previous baseline on the same
machine blocks the change (or the release). Exceptions need an ADR that names the measurement, the new value and the
reason. Improvements become the new baseline.
