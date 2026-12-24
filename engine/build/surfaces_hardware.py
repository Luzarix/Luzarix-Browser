"""Row 3 behaviour (WU-B2-07): navigator.deviceMemory in every context, the JavaScript heap limit that follows the
model's memory, worker scaling that stops at the model's cores (renderer processes run on as many logical processors).
"""

from __future__ import annotations

import ctypes
import os
import statistics
import sys

# Throughput beyond the model's cores may grow by this much at most (timing noise of a busy PC).
PLATEAU = 1.15
# Further measurements when the first one shows a gain beyond the model's cores.
REPEATS = 2

MIB = 1 << 20
GIB = 1 << 30
# V8's page size; the old generation is a whole number of pages.
V8_PAGE = 256 * 1024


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


def old_generation(memory_bytes: int) -> int:
    """V8's old generation size for a 64-bit desktop with this much memory (`Heap::OldGenerationSizeFromPhysicalMemory`
    in Chrome 159): half the memory within [256 MB, 4 GB], so 8 GB already reach the maximum."""
    size = min(max(memory_bytes // 2, 256 * MIB), 4 * GIB)
    return -(-size // V8_PAGE) * V8_PAGE


def host_memory() -> int:
    """The physical memory Chrome reads on this host (`base::SysInfo::AmountOfPhysicalMemory`)."""
    if sys.platform == "win32":
        class Status(ctypes.Structure):
            _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong), ("total_phys", ctypes.c_ulonglong),
                        ("avail_phys", ctypes.c_ulonglong), ("total_file", ctypes.c_ulonglong),
                        ("avail_file", ctypes.c_ulonglong), ("total_virtual", ctypes.c_ulonglong),
                        ("avail_virtual", ctypes.c_ulonglong), ("avail_extended", ctypes.c_ulonglong)]
        status = Status(length=ctypes.sizeof(Status))
        ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status))
        return status.total_phys
    return os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES")


def expected_heap_limit(stock: int, host_bytes: int, memory_gb: int) -> int:
    """The limit a page of the model sees: the engine lowers only the old generation of the running isolate (to the
    model's), the young generation stays the host's; a model with more memory than the host keeps the host's limit."""
    return stock - max(0, old_generation(host_bytes) - old_generation(memory_gb * GIB))


def heap_limit(run_: dict) -> int | None:
    hardware = run_["reports"].get("main", {}).get("results", {}).get("hardware") or {}
    return hardware.get("js_heap_size_limit")


def throughput_by_workers(run_: dict) -> dict[int, float]:
    results = run_["reports"].get("scaling", {}).get("results", [])
    return {entry["workers"]: entry["throughput"] for entry in results}


def check_hardware(checks, contexts: list[str], label: str, run_: dict, stock: dict, model: dict) -> None:
    checks.surface = "hardware"
    memory = navigator_device_memory(model["device"]["memory_gb"])
    for context in contexts:
        hardware = run_["reports"].get(context, {}).get("results", {}).get("hardware") or {}
        checks.expect(f"{label}: {context} device memory", hardware.get("device_memory") == memory, hardware)
    mine, base = heap_limit(run_), heap_limit(stock)
    expected = expected_heap_limit(base, host_memory(), model["device"]["memory_gb"]) if base else None
    checks.expect(f"{label}: JS heap limit as on a device with the model's memory", mine is not None and
                  mine == expected, {"host": base, "model": mine, "expected": expected})


def scales_beyond(table: dict[int, float], cores: int) -> bool | None:
    """Whether workers beyond `cores` added throughput; None when the table cannot tell."""
    at_cores = table.get(cores)
    beyond = [value for workers, value in table.items() if workers > cores]
    return max(beyond) > at_cores * PLATEAU if at_cores and beyond else None


def median_table(tables: list[dict[int, float]]) -> dict[int, float]:
    """Per worker count the median of the measurements that have it."""
    counts = sorted({workers for table in tables for workers in table})
    return {workers: statistics.median(t[workers] for t in tables if workers in t) for workers in counts}


def check_scaling(checks, label: str, run_: dict, model: dict, measure=None) -> None:
    """Workers beyond the model's cores add no throughput. One measurement on a computer that is busy with other work
    can show a gain that is not there: only when the first one does, `measure` (a further run of the same model) is
    taken REPEATS times more and the medians are judged, against the same limit."""
    checks.surface = "timing"
    cores = model["device"]["cpu"]["cores"]
    tables = [throughput_by_workers(run_)]
    if measure and scales_beyond(tables[0], cores) is not False:
        tables += [throughput_by_workers(measure()) for _ in range(REPEATS)]
    judged = median_table(tables)
    checks.expect(f"{label}: worker scaling stops at {cores} cores", scales_beyond(judged, cores) is False,
                  judged if len(tables) == 1 else {"median": judged, "measurements": tables})
