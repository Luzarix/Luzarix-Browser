"""Every engine check of a built engine in one run (gate G1, WU-A-09; later the release pipeline's engine stage):
each check runs as its own process into `<out>/<name>/`, its exit code and time are recorded, and a summary
(`<out>/summary.json` and a Markdown table for the reports) says which passed.

Usage: python engine/build/engine_checks.py --out <folder> [--exe <chrome.exe>] [--only name ...] [--skip name ...]
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from pathlib import Path

import common

BUILD = Path(__file__).resolve().parent

# name → arguments after the script (`{out}` is the check's folder, `{exe}` the engine). Order: the quick probe first,
# the long browsing session last.
CHECKS: dict[str, list[str]] = {
    "probe": ["probe.py", "{exe}"],
    "parity": ["parity.py", "run", "--exe", "{exe}", "--out", "{out}"],
    "offscreen_popups": ["offscreen_popups.py", "--exe", "{exe}", "--out", "{out}"],
    "frame_ring": ["frame_ring_check.py", "--exe", "{exe}", "--out", "{out}"],
    "frame_textures": ["frame_ring_check.py", "--exe", "{exe}", "--out", "{out}", "--textures"],
    "input": ["input_check.py", "--exe", "{exe}", "--out", "{out}"],
    "surfaces": ["surfaces_check.py", "--exe", "{exe}", "--out", "{out}"],
    "tracer": ["tracer_check.py", "--exe", "{exe}", "--out", "{out}"],
    "profile_key": ["profile_key_check.py", "--exe", "{exe}", "--out", "{out}/profile_key.json"],
    "continuity": ["continuity_check.py", "--exe", "{exe}", "--out", "{out}"],
    "closed_network": ["closed_network_check.py", "--exe", "{exe}", "--out", "{out}", "--mode", "transparent"],
    "http3": ["http3_check.py", "--mode", "transparent", "--exe", "{exe}", "--out", "{out}"],
    "leaks": ["leak_check.py", "--exe", "{exe}", "--out", "{out}"],
}


def run_check(name: str, exe: Path, out: Path) -> dict:
    folder = out / name
    folder.mkdir(parents=True, exist_ok=True)
    arguments = [part.format(exe=exe, out=folder) for part in CHECKS[name]]
    started = time.monotonic()
    with (folder / "output.log").open("w", encoding="utf-8") as log:
        code = subprocess.run([sys.executable, str(BUILD / arguments[0]), *arguments[1:]], cwd=BUILD.parents[1],
                              stdout=log, stderr=subprocess.STDOUT, check=False).returncode
    return {"check": name, "passed": code == 0, "exit_code": code,
            "minutes": round((time.monotonic() - started) / 60, 1), "log": str(folder / "output.log")}


def table(results: list[dict], engine: str) -> str:
    rows = [f"| {r['check']} | {'pass' if r['passed'] else 'FAIL'} | {r['minutes']} |" for r in results]
    return "\n".join([f"Engine checks of {engine}", "", "| Check | Result | Minutes |", "|---|---|---|", *rows, ""])


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--only", nargs="*", choices=sorted(CHECKS))
    parser.add_argument("--skip", nargs="*", choices=sorted(CHECKS), default=[])
    args = parser.parse_args(argv)
    names = [n for n in (args.only or CHECKS) if n not in args.skip]
    results = []
    for name in names:
        results.append(run_check(name, args.exe, args.out))
        print(f"{'pass' if results[-1]['passed'] else 'FAIL'} {name} ({results[-1]['minutes']} min)", flush=True)
    summary = {"engine": common.Pins.read().chromium, "results": results,
               "passed": sum(r["passed"] for r in results), "failed": [r["check"] for r in results if not r["passed"]]}
    (args.out / "summary.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
    (args.out / "summary.md").write_text(table(results, summary["engine"]), encoding="utf-8")
    return 0 if not summary["failed"] else 1


if __name__ == "__main__":
    sys.exit(main())
