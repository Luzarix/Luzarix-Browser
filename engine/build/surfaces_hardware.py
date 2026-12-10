"""Row 3 behaviour (WU-B2-07): navigator.deviceMemory in every context, the JavaScript heap limit that follows the
model's memory, worker scaling that stops at the model's cores (renderer processes run on as many logical processors).
"""

from __future__ import annotations

# Throughput beyond the model's cores may grow by this much at most (timing noise of a busy PC).
PLATEAU = 1.15


def navigator_device_memory(memory_gb: int) -> float:
    """Chrome's approximation (third_party/blink/common/device_memory): the nearest power of two in MB, the lower one
    on a tie, limited to [2, 32] GB on desktops — the same as `core::NavigatorDeviceMemory`."""
    megabytes = memory_gb * 1024
    lower = 1 << (megabytes.bit_length() - 1)
    upper = lower << 1
    nearest = lower if megabytes - lower <= upper - megabytes else upper
    return min(max(nearest / 1024, 2.0), 32.0)


def header_text(value: float) -> str:
    """A number as Chrome's client hint headers write it (`8`, `0.5`)."""
    return f"{value:g}"


def heap_limit(run_: dict) -> int | None:
    hardware = run_["reports"].get("main", {}).get("results", {}).get("hardware") or {}
    return hardware.get("js_heap_size_limit")


def throughput_by_workers(run_: dict) -> dict[int, float]:
    results = run_["reports"].get("scaling", {}).get("results", [])
    return {entry["workers"]: entry["throughput"] for entry in results}


def check_hardware(checks, contexts: list[str], label: str, run_: dict, stock: dict, model: dict) -> None:
    memory = navigator_device_memory(model["device"]["memory_gb"])
    for context in contexts:
        hardware = run_["reports"].get(context, {}).get("results", {}).get("hardware") or {}
        checks.expect(f"{label}: {context} device memory", hardware.get("device_memory") == memory, hardware)
    mine, base = heap_limit(run_), heap_limit(stock)
    if memory < 32:
        checks.expect(f"{label}: JS heap limit below the host's", mine is not None and base is not None and
                      mine < base, [base, mine])


def check_scaling(checks, label: str, run_: dict, model: dict) -> None:
    """Workers beyond the model's cores add no throughput."""
    cores = model["device"]["cpu"]["cores"]
    table = throughput_by_workers(run_)
    at_cores = table.get(cores)
    beyond = [value for workers, value in table.items() if workers > cores]
    checks.expect(f"{label}: worker scaling stops at {cores} cores", at_cores and beyond and
                  max(beyond) <= at_cores * PLATEAU, table)
