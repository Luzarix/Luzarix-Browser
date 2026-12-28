"""Every engine check of a built engine in one run, as the release pipeline makes it:
each check runs as its own process into `<out>/<name>/`, its exit code and time are recorded, and a summary
(`<out>/summary.json` and a Markdown table for the reports) says which passed.

Usage: python engine/build/engine_checks.py --out <folder> [--exe <chrome.exe>] [--only name ...] [--skip name ...]
                                            [--profile full|ci] [--part 1/3] [--times N]
       python engine/build/engine_checks.py --out <folder> --join
The `ci` profile is for a hosted runner, which has no GPU: a check that needs a GPU texture is run and reported but
does not fail the run. `--part` runs one part of the checks (`check_parts.py`), `--join` sums the parts up. `--times`
repeats the checks, for a failure that comes now and then: the second round is `<out>/<name>-2`, and so on.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

import check_parts
import common
import stall_dump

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
    "reading": ["reading_check.py", "--exe", "{exe}", "--out", "{out}"],
    "clipboard": ["clipboard_check.py", "--exe", "{exe}", "--out", "{out}"],
    "pages": ["pages_check.py", "--exe", "{exe}", "--out", "{out}"],
    "elements": ["elements_check.py", "--exe", "{exe}", "--out", "{out}"],
    "script": ["script_check.py", "--exe", "{exe}", "--out", "{out}"],
    "watch": ["watch_check.py", "--exe", "{exe}", "--out", "{out}"],
    "context": ["context_check.py", "--exe", "{exe}", "--out", "{out}"],
    "rules": ["rules_check.py", "--exe", "{exe}", "--out", "{out}"],
    "processes": ["processes_check.py", "--exe", "{exe}", "--out", "{out}"],
    "workers": ["worker_requests_check.py", "--exe", "{exe}", "--out", "{out}"],
    "cdp": ["cdp_check.py", "--exe", "{exe}", "--out", "{out}"],
    "extensions": ["extensions_check.py", "--exe", "{exe}", "--out", "{out}"],
    "extension_updates": ["extension_updates_check.py", "--exe", "{exe}", "--out", "{out}"],
    "prompts": ["prompts_check.py", "--exe", "{exe}", "--out", "{out}"],
    "menus": ["menus_check.py", "--exe", "{exe}", "--out", "{out}"],
    "unseen": ["unseen_check.py", "--exe", "{exe}", "--out", "{out}"],
    "focus": ["focus_check.py", "--exe", "{exe}", "--out", "{out}"],
    "attention": ["attention_check.py", "--exe", "{exe}", "--out", "{out}"],
    "frame": ["frame_check.py", "--exe", "{exe}", "--out", "{out}"],
    "visible_screen": ["visible_screen_check.py", "--exe", "{exe}", "--out", "{out}"],
    "locale": ["locale_check.py", "--exe", "{exe}", "--out", "{out}"],
    "pictures": ["pictures_check.py", "--exe", "{exe}", "--out", "{out}"],
    "drag": ["drag_check.py", "--exe", "{exe}", "--out", "{out}"],
    "pointer": ["pointer_check.py", "--exe", "{exe}", "--out", "{out}"],
    "profile_key": ["profile_key_check.py", "--exe", "{exe}", "--out", "{out}/profile_key.json"],
    "continuity": ["continuity_check.py", "--exe", "{exe}", "--out", "{out}"],
    "cookies": ["cookies_check.py", "--exe", "{exe}", "--out", "{out}"],
    "widevine": ["widevine_check.py", "--exe", "{exe}", "--out", "{out}"],
    "protected_video": ["protected_video_check.py", "--exe", "{exe}", "--out", "{out}"],
    "text_rendering": ["text_rendering_check.py", "--exe", "{exe}", "--out", "{out}"],
    "texture_filtering": ["texture_filtering_check.py", "--exe", "{exe}", "--out", "{out}"],
    "chrome_surface": ["chrome_surface_check.py", "--exe", "{exe}", "--out", "{out}"],
    "built_in_ai": ["built_in_ai_check.py", "--exe", "{exe}", "--out", "{out}"],
    "closed_network": ["closed_network_check.py", "--exe", "{exe}", "--out", "{out}", "--mode", "transparent"],
    "background": ["background_check.py", "--exe", "{exe}", "--out", "{out}"],
    "words": ["words_check.py", "--exe", "{exe}", "--out", "{out}"],
    "names": ["names_check.py", "--exe", "{exe}", "--out", "{out}"],
    "network_errors": ["network_errors_check.py", "--exe", "{exe}", "--out", "{out}"],
    "own_ports": ["own_ports_check.py", "--exe", "{exe}", "--out", "{out}"],
    "own_pages": ["own_pages_check.py", "--exe", "{exe}", "--out", "{out}"],
    "http3": ["http3_check.py", "--mode", "transparent", "--exe", "{exe}", "--out", "{out}"],
    "webrtc": ["webrtc_check.py", "--exe", "{exe}", "--out", "{out}"],
    "reporting": ["reporting_check.py", "--exe", "{exe}", "--out", "{out}"],
    "leaks": ["leak_check.py", "--exe", "{exe}", "--out", "{out}"],
}

REPORT_ONLY_IN_CI = {"frame_textures"}
# Arguments a check takes on a CI runner only: nobody looks at its desktop, so what needs a desktop in front has it there.
CI_ARGS = {"parity": ["--on-desktop"], "attention": ["--on-desktop"]}


def run_check(name: str, exe: Path, out: Path, ci: bool = False, turn: int = 1) -> dict:
    folder = out / (name if turn == 1 else f"{name}-{turn}")
    folder.mkdir(parents=True, exist_ok=True)
    arguments = [part.format(exe=exe, out=folder) for part in CHECKS[name]] + (CI_ARGS.get(name, []) if ci else [])
    started = time.monotonic()
    with (folder / "output.log").open("w", encoding="utf-8") as log:
        code = subprocess.run([sys.executable, str(BUILD / arguments[0]), *arguments[1:]], cwd=BUILD.parents[1],
                              stdout=log, stderr=subprocess.STDOUT, check=False,
                              env={**os.environ, stall_dump.FOLDER: str(folder)}).returncode
    return {"check": name, "passed": code == 0, "exit_code": code,
            "minutes": round((time.monotonic() - started) / 60, 1), "log": str(folder / "output.log")}


def verdict(result: dict, ci: bool) -> str:
    if result["passed"]:
        return "pass"
    return "FAIL (reported only)" if ci and result["check"] in REPORT_ONLY_IN_CI else "FAIL"


def blocking_failures(results: list[dict], ci: bool) -> list[str]:
    return [r["check"] for r in results if not r["passed"] and not (ci and r["check"] in REPORT_ONLY_IN_CI)]


def table(results: list[dict], engine: str, ci: bool = False) -> str:
    rows = [f"| {r['check']} | {verdict(r, ci)} | {r['minutes']} |" for r in results]
    return "\n".join([f"Engine checks of {engine}", "", "| Check | Result | Minutes |", "|---|---|---|", *rows, ""])


def local_exe() -> Path:
    """The dev build of a local work root: only looked up when no `--exe` is given (a CI release job has an unpacked
    engine and no work root; 2026-12-17 the first release job stopped here)."""
    return common.dev_exe()


def report(out: Path, summary: dict, name: str = "summary") -> int:
    """Writes the summary and its table; the exit code of the run."""
    (out / f"{name}.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
    text = table(summary["results"], summary["engine"], summary["profile"] == "ci")
    (out / f"{name}.md").write_text(text, encoding="utf-8")
    return 0 if not summary["failed"] else 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine to check (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--only", nargs="*", choices=sorted(CHECKS))
    parser.add_argument("--skip", nargs="*", choices=sorted(CHECKS), default=[])
    parser.add_argument("--profile", choices=("full", "ci"), default="full")
    parser.add_argument("--part", type=check_parts.part_number, help="one part of the checks: 1/3, 2/3, 3/3")
    parser.add_argument("--times", type=int, default=1, help="how often every check runs")
    parser.add_argument("--join", action="store_true", help="only sum up the parts that lie in the folder")
    args = parser.parse_args(argv)
    names = [n for n in (args.only or CHECKS) if n not in args.skip]
    if args.join:
        return report(args.out, check_parts.join(args.out, names))
    names = check_parts.part(names, *args.part) if args.part else names
    exe = args.exe or local_exe()
    ci = args.profile == "ci"
    results = []
    for turn, name in ((turn, name) for turn in range(1, args.times + 1) for name in names):
        results.append(run_check(name, exe, args.out, ci, turn))
        print(f"{'pass' if results[-1]['passed'] else 'FAIL'} {name} ({results[-1]['minutes']} min)", flush=True)
    summary = {"engine": common.Pins.read().chromium, "profile": args.profile, "results": results,
               "passed": sum(r["passed"] for r in results), "failed": blocking_failures(results, ci)}
    return report(args.out, summary, f"summary-{args.part[0]}" if args.part else "summary")


if __name__ == "__main__":
    sys.exit(main())
