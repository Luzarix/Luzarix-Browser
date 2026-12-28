"""The profiles the engine opens beside Google Chrome (`drift_check.py`).

- `named`: only the name of the browser and of this Windows is the profile's. All else is Chrome's own value, so
  whatever differs is a fault of the engine under every profile.
- `twin`: a profile that describes this very computer, made of what Google Chrome just answered on it. Every surface is
  in the engine's hands, and its pages must answer as Chrome's do all the same: whatever differs is a trace the engine
  leaves where it puts a profile's values in place of the computer's.
"""

from __future__ import annotations

import copy
import ctypes
import functools
import json
import platform
from ctypes import wintypes

from report_rows import COVERAGE
from surfaces_run import SURFACES

NAMED = {"user_agent", "client_hints"}   # the surfaces that make the engine Google Chrome
DEFAULT_CHARSET = 1
SET = "this-computer"
ENOUGH_FOR_AI_MB = 16384


class LogFont(ctypes.Structure):
    _fields_ = [("numbers", wintypes.LONG * 5), ("flags", wintypes.BYTE * 8), ("lfFaceName", wintypes.WCHAR * 32)]


@functools.cache
def installed_fonts() -> list[str]:
    """The font families of this Windows, without those for vertical writing."""
    found: set[str] = set()

    @ctypes.WINFUNCTYPE(ctypes.c_int, ctypes.POINTER(LogFont), ctypes.c_void_p, wintypes.DWORD, wintypes.LPARAM)
    def each(font, _metric, _kind, _parameter) -> int:
        found.add(font.contents.lfFaceName)
        return 1

    user32, gdi32 = ctypes.WinDLL("user32"), ctypes.WinDLL("gdi32")
    user32.GetDC.restype = wintypes.HDC
    user32.ReleaseDC.argtypes = [wintypes.HWND, wintypes.HDC]
    gdi32.EnumFontFamiliesExW.argtypes = [wintypes.HDC, ctypes.POINTER(LogFont), ctypes.c_void_p, wintypes.LPARAM,
                                          wintypes.DWORD]
    wanted = LogFont()
    wanted.flags[3] = DEFAULT_CHARSET
    context = user32.GetDC(None)
    gdi32.EnumFontFamiliesExW(context, ctypes.byref(wanted), each, 0, 0)
    user32.ReleaseDC(None, context)
    return sorted(name for name in found if name and not name.startswith("@"))


def base() -> dict:
    model = json.loads((SURFACES / "models" / "windows10-gtx1650.json").read_text(encoding="utf-8"))
    build = platform.version().split(".")[-1]
    model["device"]["os"].update(version="11" if int(build) >= 22000 else "10", build=build)
    return model


def named(films: bool = False) -> dict:
    """PlayReady is kept where Chrome offers it on this computer (`films`)."""
    model = base()
    model["disabled_surfaces"] = sorted(set(COVERAGE) - NAMED - ({"eme"} if films else set()))
    return model


def twin(page: dict) -> dict:
    """`page`: what the probes in Google Chrome's own window answered."""
    model = copy.deepcopy(base())
    device, screen, media = model["device"], page["screen"], page["media_queries"]
    device.update(
        cpu={"cores": page["hardware"]["hardware_concurrency"]}, memory_gb=page["hardware"]["device_memory"],
        gpu={"set": SET, "version": 1}, screens=[screen_of(screen, media)], window=window_of(screen, device["os"]),
        fonts={"set": SET, "version": 1}, voices={"set": SET, "version": 1},
        touch_points=page["touch"]["max_touch_points"], battery=battery_of(page["battery"]),
        audio={name: page["audio"]["output"][name] for name in ("sample_rate", "max_channel_count")},
        media_devices={ours: page["media_devices"]["counts"][chromes] for ours, chromes in (
            ("cameras", "videoinput"), ("microphones", "audioinput"), ("speakers", "audiooutput"))},
        theme={"color_scheme": media["color_scheme"], "reduced_motion": media["reduced_motion"] == "reduce",
               "contrast": media["contrast"], "forced_colors": media["forced_colors"] == "active",
               "inverted_colors": media["inverted_colors"] == "inverted"})
    model.update(
        gpu=gpu_of(page), fonts=installed_fonts(), languages=page["locale"]["languages"],
        timezone=page["timezone"]["zone"], disabled_surfaces=[],
        voices={"voices": [{"name": voice["name"], "lang": voice["lang"], "local_service": voice["local"],
                            "default": voice["default"]} for voice in page["voices"]["voices"]]})
    return model


def screen_of(screen: dict, media: dict) -> dict:
    return {"width": screen["width"], "height": screen["height"], "avail_width": screen["avail_width"],
            "avail_height": screen["avail_height"], "dpr": screen["dpr"], "color_depth": screen["color_depth"],
            "refresh_hz": 60, "gamut": media["color_gamut"], "hdr": media["dynamic_range"] == "high"}


def window_of(screen: dict, system: dict) -> dict:
    return {"width": screen["avail_width"], "height": screen["avail_height"], "x": 0, "y": 0,
            "frame": f"windows-{system['version']}", "maximized": True}


def battery_of(battery: dict) -> dict | str:
    """A computer without one answers as a full one on power."""
    if battery["charging"] and battery["level"] == 1:
        return "none"
    return {"level_percent": round(battery["level"] * 100), "charging": battery["charging"]}


def gpu_of(page: dict) -> dict:
    first = page["webgl"]["webgl"]
    views = {name: {"parameters": view["parameters"], "extensions": view["extensions"],
                    "shader_precision": view["precisions"]}
             for name, view in page["webgl"].items() if view and "parameters" in view}
    kept = {name: value for name, value in base()["gpu"].items() if name not in ("webgl", "webgl2", "webgpu")}
    gpu = {**kept, "id": SET, "unmasked_vendor": first["unmasked_vendor"],
           "unmasked_renderer": first["unmasked_renderer"], **views}
    if (page["answers"].get("models") or {}).get("LanguageModel") not in (None, "unavailable"):
        gpu["vram_mb"] = ENOUGH_FOR_AI_MB
    adapter = page["webgpu"]
    if adapter and adapter.get("info"):
        gpu["webgpu"] = {**adapter["info"], "features": adapter["features"], "limits": adapter["limits"]}
    return gpu
