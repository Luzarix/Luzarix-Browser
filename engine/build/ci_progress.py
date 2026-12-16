"""Whether a restored build state is still a build in progress. A job that unpacks the earlier job's tree and finds that
ninja wants to redo most of it (file times lost, a path changed, a toolchain file replaced) would silently spend its
five hours compiling what was already compiled. The steps ninja still has to run (`ninja -n`) are recorded when a state
is packed and compared when it is unpacked; a restore that made the build longer is refused at once.

Usage: python engine/build/ci_progress.py --root <work root> --config official     (prints the steps still to run)
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

from common import layout_for, read_json, write_json

PROGRESS_FILE = "chain-progress.json"
TOTAL = re.compile(r"^\[\d+/(\d+)\]", re.MULTILINE)
# What may legitimately be redone after a restore: the files the series rewrites, generated files that are touched.
TOLERANCE = 1.05
SLACK = 300


class StateInvalid(Exception):
    """The restored state makes ninja redo what the earlier job did."""


def remaining_steps(root: str | None, config: str, target: str = "chrome") -> int:
    """How many steps ninja would run now: the total of its dry-run's first progress line (0 when nothing is to do)."""
    layout = layout_for(root)
    ninja = layout.src / "third_party" / "ninja" / "ninja.exe"
    done = subprocess.run([str(ninja), "-C", str(layout.out(config)), "-n", target], cwd=layout.src, check=False,
                          capture_output=True, text=True, encoding="utf-8", errors="replace")
    found = TOTAL.search(done.stdout)
    return int(found[1]) if found else 0


def progress_file(root: str | None) -> Path:
    return layout_for(root).state / PROGRESS_FILE


def record(root: str | None, config: str, hop: int) -> int:
    """Notes the steps still to run, to be packed with the state."""
    remaining = remaining_steps(root, config)
    write_json(progress_file(root), {"remaining": remaining, "hop": hop})
    return remaining


def check(root: str | None, config: str) -> tuple[int, int | None]:
    """Compares the steps to run now with the ones recorded when the state was packed: `(now, recorded)`; `recorded`
    is None for a state without a record (the first job). Raises `StateInvalid` when the restore made the build longer."""
    recorded = (read_json(progress_file(root), {}) or {}).get("remaining")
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
