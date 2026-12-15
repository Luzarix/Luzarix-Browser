"""Row 20 behaviour (WU-B2-14): the storage quota a page sees is a share of the model's disk. The quota is also limited
by the real free space, so the check uses two small disks whose quotas stay below it: their quotas must keep the
disks' ratio and stay inside the disk."""

from __future__ import annotations

import copy
from pathlib import Path

from surfaces_run import results, run

GIB = 1 << 30
SMALL, LARGE = 24, 36
# The quotas of two disks keep their ratio, within the rounding of the quota's own arithmetic.
TOLERANCE = 0.03


def quota_of(exe: Path, model: dict, disk_gb: int) -> int | None:
    sized = copy.deepcopy(model)
    sized["device"]["storage_gb"] = disk_gb
    return (results(run(exe, sized), "main").get("storage_quota") or {}).get("quota")


def check_quota(checks, exe: Path, model: dict) -> dict:
    small, large = quota_of(exe, model, SMALL), quota_of(exe, model, LARGE)
    ratio = large / small if small and large else None
    checks.expect(f"storage quota of a {SMALL} GB disk inside the disk", bool(small) and small <= SMALL * GIB, small)
    checks.expect(f"storage quota follows the disk ({SMALL} -> {LARGE} GB)",
                  ratio is not None and abs(ratio - LARGE / SMALL) <= TOLERANCE * LARGE / SMALL, [small, large])
    return {"small": small, "large": large, "ratio": ratio}
