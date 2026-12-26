"""Builds a configured tree with ninja. Resumable: stopping (or the time budget) loses nothing, the next run continues.

`--keep-going` keeps compiling every target that does not depend on a failed step (useful when a few files fail for
a missing system component: the rest is done, the next run builds only what remains).

Usage: python engine/build/build.py [--root <work root>] [--config dev|official] [--time-budget <minutes>]
                                    [--keep-going] [targets...]   (default target: chrome)
"""

from __future__ import annotations

import argparse
import subprocess
import time
from datetime import datetime

from common import Layout, layout_for, log, read_json, write_json
from process_tree import ProcessTree
from vs_env import build_env

STATS = "build-runs.json"


def ninja_command(layout: Layout, config: str, targets: list[str], keep_going: bool, jobs: int | None) -> list[str]:
    command = [str(layout.src / "third_party" / "ninja" / "ninja.exe"), "-C", str(layout.out(config))]
    if keep_going:
        command += ["-k", "0"]
    if jobs:
        command += ["-j", str(jobs)]
    return command + targets


def run_with_budget(command: list[str], cwd, env: dict, budget_minutes: float | None, log_path) -> int:
    """Runs ninja, logging to `log_path`; ends it, with every compiler and linker it started, when the time budget is
    spent (exit code 124)."""
    log(" ".join(command))
    with (open(log_path, "a", encoding="utf-8", errors="replace") as log_file,
          ProcessTree(command, cwd=cwd, env=env, stdout=log_file, stderr=subprocess.STDOUT) as ninja):
        try:
            return ninja.wait(budget_minutes * 60 if budget_minutes else None)
        except subprocess.TimeoutExpired:
            log(f"time budget spent; ending {ninja.running()} processes; run again to continue")
            return 124


def record(layout: Layout, entry: dict) -> None:
    path = layout.state / STATS
    runs = read_json(path, [])
    runs.append(entry)
    write_json(path, runs)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", help="engine work root")
    parser.add_argument("--config", choices=["dev", "official"], default="dev")
    parser.add_argument("--time-budget", type=float, help="minutes, then stop (resumable)")
    parser.add_argument("--keep-going", action="store_true", help="ninja -k 0")
    parser.add_argument("-j", type=int, dest="jobs", help="parallel jobs")
    parser.add_argument("targets", nargs="*", default=["chrome"])
    args = parser.parse_args(argv)
    layout = layout_for(args.root)
    layout.state.mkdir(parents=True, exist_ok=True)
    started = time.monotonic()
    stamp = datetime.now().strftime("%Y%m%d-%H%M%S")
    log_path = layout.state / f"build-{args.config}-{stamp}.log"
    command = ninja_command(layout, args.config, args.targets, args.keep_going, args.jobs)
    code = run_with_budget(command, layout.src, build_env(), args.time_budget, log_path)
    minutes = round((time.monotonic() - started) / 60, 1)
    record(layout, {"started": stamp, "config": args.config, "targets": args.targets, "exit": code,
                    "minutes": minutes, "log": log_path.name})
    log(f"ninja exit {code} after {minutes} min; log {log_path}")
    return code


if __name__ == "__main__":
    raise SystemExit(main())
