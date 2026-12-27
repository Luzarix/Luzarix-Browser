# 0020 — A dense hour instead of a day

- Status: accepted
- Date: 2026-12-27

## Context

The reliability target was a run of 24 hours with 50 profiles and 1000 starts and stops in a row. A day of it keeps a
computer busy for a day, breaks off with every power cut and update of the system, and says little more than its first
hours: most leaks show in what is done, not in the time that passes. 2.4 hours at the pace of twenty people were 125
changes of profile, 70 minutes at full pace are 185.

## Decision

A version that is to be released passes, on a real computer with a graphics card:

1. every case of `tools/bench/failures.py`, with `--cycles 100`;
2. `tools/bench/soak.py --hours 1.17 --profiles 120 --at-once 20 --restart-seconds 10 --pause-seconds 3`: 70 minutes in
   which every one of the 120 profiles runs at least once and one changes place with another every ten seconds or as
   soon as the last change is done.

The rules of the verdict stay: the service's memory grows by 5 % at most, no crash, no profile that comes back changed,
no process left behind. Fewer profiles at once are allowed on a computer that is needed for other work.

## Consequences

- The check takes about 80 minutes and is repeated for every release instead of once for a few.
- What needs more than an hour to show is not found by it: a leak below 5 % an hour, or something that happens once a
  day, as a home connection's new address. `--hours 24` still works for whoever looks for that.
