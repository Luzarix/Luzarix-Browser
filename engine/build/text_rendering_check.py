"""ADR 0010: profiles differ in how their system draws text, not by noise after rendering. The same canvas text is
drawn under three models in turn (one host at a time) — the host's own settings, a tuned ClearType and standard
smoothing with other contrast and gamma — with canvas noise off: every read-back path of one model gives the same
pixels (getImageData, PNG, drawImage, createImageBitmap), and the two text settings draw other pixels than each other
and than the host.

Usage: python engine/build/text_rendering_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import base64
import copy
import hashlib
import json
import shutil
import sys
import tempfile
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from surfaces_expect import decode_png

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PAGE = common.ENGINE / "tests" / "surfaces" / "text_rendering" / "page.html"
PROFILE = "00000000-0000-4000-8000-00000000a7e7"
SETTINGS = {
    "host": None,
    "tuned": {"smoothing": "cleartype", "pixel_structure": "rgb", "tuned": {"contrast": 0.0, "gamma": 1.0}},
    "standard": {"smoothing": "standard", "pixel_structure": "rgb", "tuned": {"contrast": 1.0, "gamma": 2.2}},
}


def model_with(text: dict | None) -> dict:
    model = copy.deepcopy(json.loads(MODEL.read_text(encoding="utf-8")))
    model["noise"]["canvas"] = False
    if text:
        model["device"]["text_rendering"] = text
    return model


def run(exe: Path, model: dict) -> dict | None:
    """One host with one context of `model`: the page's read-backs as SHA-256 of their pixels."""
    work = Path(tempfile.mkdtemp(prefix="lb-text-"))
    pages = Pages({"/": PAGE.read_bytes()})
    route = Route()
    host = Host(exe, work / "host", route=route)
    try:
        host.start()
        host.open(PROFILE, model, work / "user-data", [pages.url("/")], restore_session=False)
        if not pages.wait(1, 60):
            return None
        report = pages.reports[0]
        reads = {name: base64.b64decode(value) for name, value in report.items() if name != "png"}
        reads["png"] = decode_png(base64.b64decode(report["png"]))[2]
        return {name: hashlib.sha256(data).hexdigest() for name, data in reads.items()}
    finally:
        host.stop()
        route.close()
        pages.close()
        shutil.rmtree(work, ignore_errors=True)


def verdict(results: dict[str, dict | None]) -> dict[str, bool]:
    checks = {f"{name}: the page reported": bool(result) for name, result in results.items()}
    for name, result in results.items():
        checks[f"{name}: every read-back path gives the same pixels"] = bool(result) and len(set(result.values())) == 1
    sha = {name: (result or {}).get("get_image_data") for name, result in results.items()}
    checks["tuned ClearType draws other text than the host"] = sha["tuned"] not in (None, sha["host"])
    checks["standard smoothing draws other text than the host"] = sha["standard"] not in (None, sha["host"])
    checks["the two settings draw other text than each other"] = sha["tuned"] not in (None, sha["standard"])
    return checks


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    results = {name: run(args.exe, model_with(text)) for name, text in SETTINGS.items()}
    checks = verdict(results)
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    (args.out / "text_rendering.json").write_text(json.dumps({"checks": checks, "runs": results}, indent=1),
                                                  encoding="utf-8")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
