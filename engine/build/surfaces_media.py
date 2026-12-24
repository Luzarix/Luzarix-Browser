"""Row 15 (WU-B2-13): enumerateDevices() in every window gives at most as many devices of each kind as the model has,
never more than the host has (a device is only hidden, never invented); disabled, the host's devices stay."""

from __future__ import annotations

import copy

from surfaces_run import results

WINDOWS = ["main", "iframe-same", "iframe-cross"]
KINDS = {"audioinput": "microphones", "videoinput": "cameras", "audiooutput": "speakers"}


def without_cameras(model: dict) -> dict:
    """The model with no camera: a page must then see none, whatever the host has."""
    changed = copy.deepcopy(model)
    changed["device"]["media_devices"] = {**changed["device"].get("media_devices", {}), "cameras": 0}
    return changed


def expected_counts(stock: dict, model: dict) -> dict:
    devices = model["device"].get("media_devices") or {}
    return {kind: min(stock.get(kind, 0), devices.get(name, 1)) for kind, name in KINDS.items()}


def check_media_devices(checks, stock: dict, runs: list[tuple[str, dict, dict]], disabled: dict | None) -> None:
    """`runs`: (label, run, model). Counts compare with the run without a model in the same window."""
    checks.surface = "media_devices"
    for context in WINDOWS:
        base = (results(stock, context).get("media_devices") or {}).get("counts") or {}
        for label, run_, model in runs:
            seen = (results(run_, context).get("media_devices") or {}).get("counts")
            want = expected_counts(base, model)
            checks.expect(f"{label}: {context} media devices as the model has", seen == want, [want, seen])
        off = (results(disabled or {"reports": {}}, context).get("media_devices") or {}).get("counts")
        if disabled:
            checks.expect(f"disabled {context}: media devices native", off == base, [base, off])
