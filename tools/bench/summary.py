"""The arithmetic of the bench and of the long run: percentiles, growth, and the verdict against the targets."""

from __future__ import annotations

from statistics import median

MB = 1024 * 1024

# What a measurement may be at most, for the process model in use: every profile has an engine of its own (ADR 0004).
TARGETS = {
    "service_idle_cpu_percent": 0.5,
    "service_idle_mb": 40,
    "service_used_mb": 40,
    "start_ms": 1200,
    "profile_blank_mb": 180,
    "profile_site_mb": 350,
    "input_p95_ms": 4,
    "tracer_p95_ms": 50,
    "frame_ms": 25,
}
GROWTH_PERCENT = 5


def percentile(values: list[float], percent: float) -> float:
    """The nearest-rank percentile."""
    ordered = sorted(values)
    rank = max(1, -(-len(ordered) * percent // 100))
    return ordered[int(rank) - 1]


def growth(values: list[float]) -> float:
    """How much the last tenth of a series is above its first tenth, in percent (medians, so that one peak does not
    count)."""
    part = max(1, len(values) // 10)
    first, last = median(values[:part]), median(values[-part:])
    return (last - first) / first * 100 if first else 0.0


def misses(measured: dict[str, float]) -> list[str]:
    """The targets a run did not meet or did not measure."""
    faults = []
    for name, most in TARGETS.items():
        value = measured.get(name)
        if value is None:
            faults.append(f"{name}: not measured")
        elif value > most:
            faults.append(f"{name}: {value:.1f}, at most {most}")
    return faults


def regressions(measured: dict[str, float], before: dict[str, float]) -> list[str]:
    """What became worse than in an earlier run by more than the allowed share."""
    return [f"{name}: {measured[name]:.1f} after {before[name]:.1f}" for name in TARGETS
            if name in measured and before.get(name) and measured[name] > before[name] * (1 + GROWTH_PERCENT / 100)]


def long_run(legs: list[list[dict]], crashes: int, orphans: int, changed: int) -> dict:
    """The verdict of a long run. `legs`: for each part of it that ran without a break the samples {service_bytes,
    service_handles, engine_bytes, engine_handles, running}, taken while the wanted number of profiles ran; the part
    that grew most counts. `changed`: profiles that came back without their data or with other looks."""
    series = {name: max(growth([sample[name] for sample in leg]) for leg in legs)
              for name in ("service_bytes", "service_handles", "engine_bytes", "engine_handles")} if legs else {}
    faults = [f"{name} grew by {value:.1f} %" for name, value in series.items()
              if name.startswith("service") and value > GROWTH_PERCENT]
    faults += [f"{crashes} crashes"] if crashes else []
    faults += [f"{orphans} engine processes left after the end"] if orphans else []
    faults += [f"{changed} profiles came back changed"] if changed else []
    faults += [] if legs else ["no samples"]
    return {"growth_percent": {name: round(value, 2) for name, value in series.items()}, "took": took(legs),
            "crashes": crashes, "orphans": orphans, "changed": changed, "faults": faults}


def took(legs: list[list[dict]]) -> dict[str, dict[str, float]]:
    """How long profiles took to stop and to start while the others worked: usually, and at the worst."""
    values = {name: [sample[name] for leg in legs for sample in leg if sample.get(name)]
              for name in ("stop_seconds", "start_seconds")}
    return {name: {"median": median(seconds), "worst": max(seconds)} for name, seconds in values.items() if seconds}
