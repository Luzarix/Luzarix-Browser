"""Row 20 behaviour (WU-B2-14): the storage quota a page sees. Since Chrome 159 reports a static quota to pages
(`kStaticStorageQuota`, on by default): usage + 10 GiB on any disk of 10 GiB or more, the disk's own size rounded up
to whole GiB below that. A model's disk is at least 16 GB (`lbp/1`), so every profile must see usage + 10 GiB, as a
real Chrome does on any ordinary computer; the model's disk still sizes the real pool behind it (eviction). The check
uses two disk sizes and expects the same reported quota for both."""

from __future__ import annotations

import copy
from pathlib import Path

from surfaces_run import results, run

GIB = 1 << 30
SMALL, LARGE = 24, 36
STATIC_QUOTA = 10 * GIB


def quota_of(exe: Path, model: dict, disk_gb: int) -> dict:
    sized = copy.deepcopy(model)
    sized["device"]["storage_gb"] = disk_gb
    return results(run(exe, sized), "main").get("storage_quota") or {}


def check_reported_quota(checks, disk_gb: int, seen: dict) -> None:
    checks.surface = "storage_quota"
    reported = (seen.get("quota") or 0) - (seen.get("usage") or 0)
    checks.expect(f"storage quota of a {disk_gb} GB disk as Chrome reports it (usage + 10 GiB)",
                  reported == STATIC_QUOTA, seen)


def check_quota(checks, exe: Path, model: dict) -> dict:
    small, large = quota_of(exe, model, SMALL), quota_of(exe, model, LARGE)
    for disk, seen in ((SMALL, small), (LARGE, large)):
        check_reported_quota(checks, disk, seen)
    return {"small": small.get("quota"), "large": large.get("quota")}
