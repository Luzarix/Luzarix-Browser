"""Whether a restored build state is still a build in progress. A job that unpacks the earlier job's tree and finds that
ninja wants to redo most of it (file times lost, a path changed, a toolchain file replaced) would silently spend its
five hours compiling what was already compiled. The steps ninja still has to run (`ninja -n`) are recorded when a state
is packed and compared when it is unpacked; a restore that made the build longer is refused at once. A chain that goes
on with other sources (a repair started over a state that is hours of work) is longer for a good reason: the state names
the inputs it was made from, and only a state of the same inputs is compared.

Usage: python engine/build/ci_progress.py --root <work root> --config official     (prints the steps still to run)
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

import ci_channel as channel
from common import ENGINE, layout_for, read_json, write_json
from vs_env import build_env

PROGRESS_FILE = "chain-progress.json"
TOTAL = re.compile(r"^\[\d+/(\d+)\]", re.MULTILINE)
REGENERATING = "Regenerating ninja files"
# What may legitimately be redone after a restore: the files the series rewrites, generated files that are touched.
TOLERANCE = 1.05
SLACK = 300


class StateInvalid(Exception):
    """The restored state makes ninja redo what the earlier job did."""


def dry_run(root: str | None, config: str, arguments: list[str]) -> str:
    layout = layout_for(root)
    ninja = layout.src / "third_party" / "ninja" / "ninja.exe"
    done = subprocess.run([str(ninja), "-C", str(layout.out(config)), *arguments], cwd=layout.src, check=False,
                          capture_output=True, text=True, encoding="utf-8", errors="replace", env=build_env())
    return done.stdout


def remaining_steps(root: str | None, config: str, target: str = "chrome") -> int:
    """How many steps ninja would run now: the total of its dry-run's first progress line (0 when nothing is to do).
    A dry run that finds the build files out of date pretends to regenerate them and stops (its only line is
    `[1/1] Regenerating ninja files`, which says nothing about the build): the files are regenerated for real, which a
    build does first anyway, and the dry run is made again."""
    output = dry_run(root, config, ["-n", target])
    if REGENERATING in output:
        dry_run(root, config, ["build.ninja"])
        output = dry_run(root, config, ["-n", target])
    found = TOTAL.search(output)
    return int(found[1]) if found else 0


def progress_file(root: str | None) -> Path:
    return layout_for(root).state / PROGRESS_FILE


def record(root: str | None, config: str, hop: int) -> int:
    """Notes the steps still to run, to be packed with the state."""
    remaining = remaining_steps(root, config)
    write_json(progress_file(root), {"remaining": remaining, "hop": hop, "inputs": channel.inputs_hash(ENGINE)})
    return remaining


def check(root: str | None, config: str) -> tuple[int, int | None]:
    """Compares the steps to run now with the ones recorded when the state was packed: `(now, recorded)`; `recorded`
    is None for a state without a record (the first job) or of other inputs. Raises `StateInvalid` when the restore made
    the build longer."""
    saved = read_json(progress_file(root), {}) or {}
    recorded = saved.get("remaining") if saved.get("inputs") == channel.inputs_hash(ENGINE) else None
    now = remaining_steps(root, config)
    if recorded is not None and now > recorded * TOLERANCE + SLACK:
        raise StateInvalid(f"ninja wants {now} steps after the restore, the state was packed with {recorded} to go: "
                           "file times or paths did not survive, and the earlier work would be done again")
    return now, recorded


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root")
    parser.add_argument("--config", default="official")
    args = parser.parse_args(argv)
    print(json.dumps({"remaining": remaining_steps(args.root, args.config)}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
