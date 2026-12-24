"""ADR 0012: the anisotropic filtering a graphics driver forces changes the samplers, and nothing a page can ask for. The
scenes of `engine/tests/surfaces/texture_filtering` run in the window, a frame and a worker of five hosts in turn: the
driver's default, 8x twice, 16x, and 8x with WebGL left native. A forced level must draw what the default host draws when
the page itself asks for that level, twice alike and in every context; pictures without a squeezed linear texture and
every answer of the context stay those of the default. Last, a host refuses a profile of another level.

Without a Direct3D GPU (a CI runner) nothing filters like a driver: the pictures are not compared, the refusal is.

Usage: python engine/build/texture_filtering_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import copy
import json
import shutil
import sys
import tempfile
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host, Route

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
SCENES = common.ENGINE / "tests" / "surfaces" / "texture_filtering"
FILES = {"/": "page.html", "/frame.html": "frame.html", "/scenes.js": "scenes.js", "/worker.js": "worker.js"}
PROFILE = "00000000-0000-4000-8000-00000000f117"
VARIABLE = "LUZARIX_ANISOTROPIC_FILTERING"
# Run → the level of the model, and whether WebGL is left native (the host then runs with the computer's own driver).
RUNS = {"default": (None, False), "x8": (8, False), "x8 again": (8, False), "x16": (16, False), "native": (8, True)}
FORCED = {"x8": "8", "x16": "16"}
CONTEXTS = ("window", "frame", "worker")
# Linear samplers follow the driver, whatever they draw; a strong squeeze shows it on every GPU.
FOLLOWS = ("single", "mipmapped", "linear_near_mipmap", "smaller", "smaller_near_mipmap")
CHANGED = ("single", "mipmapped")
KEPT = ("nearest", "nearest_mipmaps", "exact", "enlarged", "triangle")


def model_with(level: int | None, native: bool) -> dict:
    model = copy.deepcopy(json.loads(MODEL.read_text(encoding="utf-8")))
    if level:
        model["device"]["graphics_driver"] = {"anisotropic_filtering": f"x{level}"}
    if native:
        model["disabled_surfaces"] = ["webgl"]
    return model


def host_env(level: int | None) -> dict[str, str]:
    """The environment the service starts such a host with."""
    return {VARIABLE: str(level)} if level else {}


def run(exe: Path, level: int | None, native: bool) -> dict | None:
    """One host with one context: what the page reported."""
    work = Path(tempfile.mkdtemp(prefix="lb-filtering-"))
    pages = Pages({path: (SCENES / name).read_bytes() for path, name in FILES.items()})
    route = Route()
    host = Host(exe, work / "host", route=route, env=host_env(None if native else level))
    try:
        host.start()
        host.open(PROFILE, model_with(level, native), work / "user-data", [pages.url("/")], restore_session=False)
        return pages.reports[0] if pages.wait(1, 120) else None
    finally:
        host.stop()
        route.close()
        pages.close()
        shutil.rmtree(work, ignore_errors=True)


def refusal(exe: Path) -> str:
    """The error a host of 8x answers to a profile of 16x with; empty when it opens the profile."""
    work = Path(tempfile.mkdtemp(prefix="lb-filtering-"))
    route = Route()
    host = Host(exe, work / "host", route=route, env=host_env(8))
    try:
        host.start()
        host.open(PROFILE, model_with(16, False), work / "user-data", [], restore_session=False)
        return ""
    except EngineError as error:
        return error.kind
    finally:
        host.stop()
        route.close()
        shutil.rmtree(work, ignore_errors=True)


def filters_like_a_driver(report: dict | None) -> bool:
    """Whether the default host draws on a Direct3D GPU that tells the levels apart."""
    webgl = ((report or {}).get("window") or {}).get("webgl") or {}
    asked = webgl.get("asked") or {}
    pictures = [webgl.get("pictures", {}).get("single"), *(asked.get(level, {}).get("single") for level in ("8", "16"))]
    return "Direct3D" in (webgl.get("renderer") or "") and None not in pictures and len(set(pictures)) == 3


def same_everywhere(report: dict) -> dict[str, bool]:
    """One run by itself: the contexts agree, WebGL 1 draws what WebGL 2 draws, every read-back gives the picture."""
    first = report["window"]
    checks = {"the window, a frame and a worker draw alike": all(report[name] == first for name in CONTEXTS)}
    checks["WebGL 1 and WebGL 2 draw alike"] = first["webgl"]["pictures"] == first["webgl2"]["pictures"]
    checks["readPixels, drawImage and PNG agree"] = all(
        set(first[kind]["reads"].values()) == {first[kind]["pictures"]["single"]} for kind in ("webgl", "webgl2"))
    return checks


def against_default(default: dict, forced: dict, level: str) -> dict[str, bool]:
    """The window of a forced run against the default one."""
    checks = {}
    for kind in ("webgl", "webgl2"):
        base, mine = default[kind], forced[kind]
        checks[f"{kind}: draws what a page gets by asking for the level"] = all(
            mine["pictures"][scene] == base["asked"][level][scene] for scene in FOLLOWS)
        checks[f"{kind}: draws other pictures than the default"] = all(
            mine["pictures"][scene] != base["pictures"][scene] for scene in CHANGED)
        checks[f"{kind}: every other picture stays"] = all(
            mine["pictures"][scene] == base["pictures"][scene] for scene in KEPT)
        checks[f"{kind}: every answer stays"] = mine["answers"] == base["answers"] and mine["error"] == base["error"]
        checks[f"{kind}: a level the page asks for does not beat the driver's"] = all(
            mine["asked"][asked]["single"] == base["asked"][level]["single"] for asked in mine["asked"])
    checks["canvas 2D: a picture drawn 1:1 stays"] = default["canvas"]["exact"] == forced["canvas"]["exact"]
    if (default.get("webgpu") or {}).get("pictures"):
        base, mine = default["webgpu"], forced["webgpu"]
        checks["webgpu: draws what a page gets by asking for the level"] = (
            mine["pictures"]["single"] == base["asked"][level] != base["pictures"]["single"])
        checks["webgpu: nearest sampling stays"] = mine["pictures"]["nearest"] == base["pictures"]["nearest"]
    return checks


def drawn(report: dict) -> list[dict]:
    """The pictures of a run without what its contexts say of themselves."""
    return [report[name][kind]["pictures"] for name in CONTEXTS for kind in ("webgl", "webgl2")]


def picture_checks(reports: dict[str, dict]) -> dict[str, bool]:
    checks = {f"{name}: {text}": passed for name, report in reports.items()
              for text, passed in same_everywhere(report).items()}
    for name, level in FORCED.items():
        checks.update({f"{name}: {text}": passed for text, passed in
                       against_default(reports["default"]["window"], reports[name]["window"], level).items()})
    checks["x8 twice: the same report"] = reports["x8"] == reports["x8 again"]
    checks["WebGL left native: the pictures of the default"] = drawn(reports["native"]) == drawn(reports["default"])
    return checks


def verdict(reports: dict[str, dict | None], refused: str) -> dict[str, bool]:
    checks = {f"{name}: the page reported": bool(report) and "error" not in report for name, report in reports.items()}
    if all(checks.values()) and filters_like_a_driver(reports["default"]):
        checks.update(picture_checks(reports))
    checks["a host refuses a profile of another level"] = refused == "not_supported"
    return checks


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    reports = {name: run(args.exe, *settings) for name, settings in RUNS.items()}
    compared = filters_like_a_driver(reports["default"])
    checks = verdict(reports, refusal(args.exe))
    if not compared:
        print("note no Direct3D GPU that filters by level: the pictures were not compared")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    (args.out / "texture_filtering.json").write_text(
        json.dumps({"checks": checks, "pictures_compared": compared, "runs": reports}, indent=1), encoding="utf-8")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
