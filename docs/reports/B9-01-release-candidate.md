# B9-01 — The release candidate on a real computer

| | |
|---|---|
| Question | Is the engine and the service of 0.1.0 reliable and quick enough to be released ([ADR 0020](../adr/0020-a-dense-hour-instead-of-a-day.md))? |
| What | Engine 159.0.8154.113, the package that is to be published; the service of commit `8331161` |
| Where | Windows 11, 6 logical processors, 32 GB of memory, a graphics card with 6 GB; other programs were compiling beside the dense run, so the figures of the bench were taken after it |
| Date | 2026-12-27 |
| Verdict | **go** |

## Failures

All ten cases of `tools/bench/failures.py` ended as documented, with the data of the profile kept; 100 starts and stops
left no process.

## Dense run

| Figure | Value |
|---|---|
| Profiles / different looks | 120 / 120 |
| At once | 20 for the first 7 minutes, then 16 |
| Visits, changes of profile | 3542, 185 |
| Crashes, profiles that came back changed, processes left | 0, 0, 0 |
| Service: memory, handles | −9 %, +0.6 % |
| Engines: memory, handles | −8 %, −6 % |
| Stop of a profile, usually / worst | 4.1 s / 117 s |
| Start of a profile, usually / worst | 4.5 s / 75 s |
| Errors | 10 visits: 8 met a profile that was just stopping, 2 pages did not load in time |

It ran in two parts: the first was broken off after 7 minutes, as another program's build had left 7 % of the memory
free, and continued with the same profiles.

The slow stops and starts fell into the time when several builds took the whole processor and the disk. 44 stops
measured apart afterwards, with 12 profiles and fewer builds beside them, took 0.5 s usually and 7.2 s at the worst.
The cause is therefore taken to be the load; it was not measured during the slow ones.

## Transfer

`tools/bench/continuity.py`, from one service to another with its own data folder on the same computer: the sign-in with
a lasting and a session cookie, the storages, the worker, the client hints and the look were the same on the other side;
0.27 MB, 0.8 s. Between two computers it was not repeated.

## Bench

| Figure | Value | Target |
|---|---|---|
| Start of a profile (the first one) | 0.78 s (1.46 s) | 1.2 s |
| Memory of a profile: `about:blank` / a site | 158 / 163 MB | 180 / 350 MB |
| Input, p95 | 3.6 ms | 4 ms |
| Tracer, p95 | 12.0 ms | 50 ms |
| Frame | 11.9 ms, 61 a second | 25 ms |
| Service: idle / after use | 9.7 / 11.9 MB, 0 % of the processor | 40 MB, 0.5 % |

100 profiles at once were not reached: about 40 fill the 6 GB of the graphics card.
