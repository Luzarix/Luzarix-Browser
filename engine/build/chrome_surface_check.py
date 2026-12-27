"""Row 36 (WU-B2-21): the engine's web API set equals Google Chrome's of the same version. One context of the test
model reports every global and the members of every interface and namespace of its window, dedicated, shared and
service worker realms; they are compared with a baseline recorded from Chrome for Testing of the pinned version
without its field-trial testing config and with the launches of `core/chrome/launches.h` (what every Google Chrome of
the version runs with). The baseline keeps the global names and a short hash of each interface's members; a
difference names the interfaces and lists the engine's members of them.

Usage: python engine/build/chrome_surface_check.py --out <folder> [--exe <chrome.exe>]
       python engine/build/chrome_surface_check.py --record <Chrome for Testing chrome.exe>   (writes the baseline)
"""

from __future__ import annotations

import argparse
import copy
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path

import common
from engine_session import Pages, Session
from lbc_host import Host, Route
from work_folder import work_folder

FOLDER = common.ENGINE / "tests" / "surfaces" / "chrome_surface"
MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
LAUNCHES = common.ENGINE / "src" / "luzarix" / "core" / "chrome" / "launches.h"
PROFILE = "00000000-0000-4000-8000-0000000c5f36"
REALMS = ("window", "dedicated", "shared", "service")
PAGE = b'<!doctype html><meta charset="utf-8"><title>surface</title><script src="/surface.js"></script>'


def baseline_path() -> Path:
    return FOLDER / f"chrome-{common.Pins.read().chromium.split('.')[0]}.json"


def pages() -> Pages:
    return Pages({"/": PAGE, "/surface.js": (FOLDER / "surface.js").read_bytes()})


def compact(report: dict) -> dict:
    """Per realm: the global names and a hash of each interface's parent and members."""
    out = {}
    for realm in REALMS:
        data = report.get(realm)
        if not data:
            out[realm] = None
            continue
        out[realm] = {"names": data["names"], "interfaces": {
            name: hashlib.sha256(json.dumps([value["parent"], value["members"]]).encode()).hexdigest()[:12]
            for name, value in sorted(data["interfaces"].items())}}
    return out


def switches_of(launches: str) -> list[str]:
    """The feature switches a header written by `chrome_launches.py` stands for."""
    lists = re.findall(r"kLaunched(?:On|Off) = \{(.*?)\};", launches, re.S)
    on, off = (["".join(re.findall(r'"([^"]*)"', part)) for part in entries.split(",\n")[:-1]] for entries in lists)
    return [f"--enable-features={','.join(on)}", f"--disable-features={','.join(off)}"]


def record(cft: Path) -> int:
    served = pages()
    args = ["--no-sandbox", "--window-size=1280,800", "--disable-field-trial-config", *switches_of(LAUNCHES.read_text(encoding="utf-8"))]
    session = Session(cft, args, desktop="lb-chrome-surface")
    try:
        session.start(served.url("/"))
        if not served.wait(1, 120):
            print("Chrome for Testing did not report")
            return 1
        report = served.reports[0]
    finally:
        session.stop()
        served.close()
    version = next((p.stem for p in cft.parent.glob("*.manifest")), "unknown")
    baseline = {"chrome": version, "recorded_with": "Chrome for Testing without the field-trial testing config, with "
                "the launches of core/chrome/launches.h", "realms": compact(report)}
    baseline_path().write_text(json.dumps(baseline, indent=0, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
    print(f"{baseline_path().name}: written from Chrome for Testing {version}")
    return 0


def engine_report(exe: Path) -> dict | None:
    model = copy.deepcopy(json.loads(MODEL.read_text(encoding="utf-8")))
    work = work_folder("lb-chrome-surface-")
    served, route = pages(), Route()
    host = Host(exe, work / "host", args=["--luzarix-window=offscreen", "--window-size=1280,800"], route=route)
    try:
        host.start()
        host.open(PROFILE, model, work / "user-data", [served.url("/")], restore_session=False)
        return served.reports[0] if served.wait(1, 120) else None
    finally:
        host.stop()
        route.close()
        served.close()
        shutil.rmtree(work, ignore_errors=True)


def compare(baseline: dict, report: dict | None, details: list[str]) -> dict[str, bool]:
    checks = {"the page reported": report is not None}
    engine = compact(report or {})
    for realm in REALMS:
        want, got = baseline["realms"].get(realm), engine.get(realm)
        if not want or not got:
            checks[f"{realm}: reported"] = bool(got)
            continue
        missing, extra = sorted(set(want["names"]) - set(got["names"])), sorted(set(got["names"]) - set(want["names"]))
        checks[f"{realm}: the same globals as Chrome"] = not missing and not extra
        if missing or extra:
            details.append(f"{realm}: globals Chrome has, the engine lacks: {missing}; the engine's extra: {extra}")
        changed = sorted(name for name in set(want["interfaces"]) & set(got["interfaces"])
                         if want["interfaces"][name] != got["interfaces"][name])
        checks[f"{realm}: the same interface members as Chrome"] = not changed
        for name in changed:
            members = report[realm]["interfaces"][name]
            details.append(f"{realm}: {name} differs; the engine's: parent {members['parent']}, {members['members']}")
    return checks


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--record", type=Path, metavar="CFT", help="write the baseline from Chrome for Testing")
    args = parser.parse_args(argv)
    if args.record:
        return record(args.record)
    if not args.out:
        parser.error("--out is required")
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    report = engine_report(args.exe)
    details: list[str] = []
    checks = compare(json.loads(baseline_path().read_text(encoding="utf-8")), report, details)
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    for line in details:
        print(f"     {line[:2000]}")
    (args.out / "chrome_surface.json").write_text(json.dumps({"checks": checks, "details": details,
                                                               "report": report}, indent=1), encoding="utf-8")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
