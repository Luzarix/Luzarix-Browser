"""Judges one device model: the engine runs without a model, with it and again after a restart, and every expectation
of the surface checks that one model can be held to (the comparisons between models are surfaces_check.py's)."""

from __future__ import annotations

from pathlib import Path

import common
from report_rows import COVERAGE
from surfaces_audio import check_audio
from surfaces_canvas import check_canvas
from surfaces_expect import expected
from surfaces_fonts import check_fonts
from surfaces_geolocation import check_geolocation, run_geolocation
from surfaces_gpu import check_gpu_behaviour, check_gpu_values, check_webgl_readback
from surfaces_hardware import check_hardware, check_scaling, navigator_device_memory
from surfaces_headers import check_headers
from surfaces_lies import check_lies, check_timers
from surfaces_media import check_media_devices
from surfaces_media_caps import check_media_capabilities
from surfaces_native import check_chrome_values
from surfaces_rects import check_client_rects
from surfaces_report import seen_value
from surfaces_run import CONTEXTS, results, run
from surfaces_screen import check_page
from surfaces_storage import check_reported_quota
from surfaces_values import Checks, check_native, check_values
from surfaces_voices import check_voices

LABEL = "profile"


def expected_of(model: dict, engine_version: str) -> dict:
    exp = expected(model, engine_version)
    exp["device_memory"] = navigator_device_memory(model["device"]["memory_gb"])
    exp["webgpu_vendor"] = (model["gpu"].get("webgpu") or {}).get("vendor")
    exp["keyboard_keys"] = (model.get("keyboard_keys") or {}).get("keys")
    return exp


def same_computer(model: dict) -> tuple[str, ...]:
    """The switches that give Chrome itself the model's screen scale and ClearType setting: rectangles, form controls
    and text pixels are then compared with what Chrome draws on such a computer. The other text settings (standard
    smoothing, another subpixel order) have no switch."""
    tuned = (model["device"].get("text_rendering") or {}).get("tuned") or {}
    return (f'--force-device-scale-factor={model["device"]["screens"][0]["dpr"]}',
            *(f"--text-{name}={value}" for name, value in tuned.items()))


def text_as_in_chrome(model: dict) -> bool:
    """Whether `same_computer` makes Chrome draw text with all the model's settings."""
    text = model["device"].get("text_rendering") or {}
    return text.get("smoothing", "cleartype") == "cleartype" and text.get("pixel_structure", "rgb") == "rgb"


def judge_values(checks: Checks, model: dict, exp: dict, stock: dict, mine: dict, again: dict, measure) -> None:
    """`measure`: a further run with the worker scaling, should the first one need repeating."""
    for label, run_ in [(LABEL, mine), (f"{LABEL} after a restart", again)]:
        check_values(checks, label, run_, exp)
        check_headers(checks, label, run_, stock, exp)
        check_gpu_values(checks, label, run_, stock, model)
    check_native(checks, stock, mine, exp)
    check_page(checks, LABEL, mine, model)
    check_chrome_values(checks, LABEL, mine)
    check_hardware(checks, CONTEXTS, LABEL, mine, stock, model)
    check_scaling(checks, LABEL, mine, model, measure)
    check_reported_quota(checks, model["device"].get("storage_gb"),
                         results(mine, "main").get("storage_quota") or {})


def judge_device(checks: Checks, model: dict, stock: dict, mine: dict, again: dict) -> None:
    check_gpu_behaviour(checks, LABEL, mine)
    check_canvas(checks, stock, mine, again, same_text=text_as_in_chrome(model))
    check_webgl_readback(checks, stock, {LABEL: mine, f"{LABEL} after a restart": again})
    check_audio(checks, stock, {LABEL: (mine, model)})
    check_client_rects(checks, stock, {LABEL: mine})
    check_fonts(checks, CONTEXTS, stock, mine, None, model)
    if "voices" in model["voices"]:
        check_voices(checks, stock, mine, None, model)
    check_media_devices(checks, stock, [(LABEL, mine, model)], None)
    check_media_capabilities(checks, stock, mine)
    check_lies(checks, LABEL, stock, mine)
    check_timers(checks, LABEL, stock, mine)


def left_native(items: list[dict], checks: Checks, model: dict, stock: dict, mine: dict) -> list[dict]:
    """Surfaces the profile turns off are Chrome's own: their expectations from the model give way to that."""
    off = set(model.get("disabled_surfaces") or [])
    if not off:
        return items
    kept = [i for i in items if i["surface"] not in off and not i["check"].endswith("first script of the first page")]
    checks.items = kept
    for name in sorted(off):
        checks.surface = name
        for probe in (COVERAGE[name].probes if name in COVERAGE else ()):
            for context in CONTEXTS:
                base, got = seen_value(stock, context, probe, {}), seen_value(mine, context, probe, {})
                checks.expect(f"{name} left native: {context} {probe}", base == got, [base, got])
    return checks.items


def judge(exe: Path, model: dict) -> dict:
    """The runs and checks of one model: {"exp", "stock", "mine", "checks", "extra"}."""
    exp = expected_of(model, common.Pins.read().chromium)
    stock = run(exe, None, scaling=True, switches=same_computer(model))
    mine = run(exe, model, scaling=True)
    again = run(exe, model)
    position = run_geolocation(exe, model)
    checks = Checks()
    judge_values(checks, model, exp, stock, mine, again, lambda: run(exe, model, scaling=True))
    judge_device(checks, model, stock, mine, again)
    check_geolocation(checks, model, position)
    items = left_native(checks.items, checks, model, stock, mine)
    return {"exp": exp, "stock": stock, "mine": mine, "checks": items, "extra": {"geolocation": position}}
