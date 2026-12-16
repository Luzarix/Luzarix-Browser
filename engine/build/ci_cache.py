"""The finished build of the engine kept between builds, so that a change of our own code does not cost a day: the tree
of the last finished build (sources and build output, packed as `ci_state.py` packs it) is kept as an artifact of the
build run, and the next build that has the same Chromium and ungoogled-chromium pins starts from it; ninja then rebuilds
only what the changed patches and component files reach. A new Chromium version finds no usable cache and builds from
scratch, then replaces the cache.

It is an artifact, not a release: nothing is published on GitHub before the owner says the final is ready (plan §21,
item 18), and a release would put the build on the public Releases page. The artifact is named after the pins it is
good for, so finding the right cache is finding an artifact by name; it is whole or it does not exist (an artifact
appears when its upload is complete). It is kept for 90 days, the most GitHub allows.

Usage: python engine/build/ci_cache.py name                                         (prints the artifact's name)
       python engine/build/ci_cache.py fetch --repository <owner/name> --out <folder>   (writes `found` to $GITHUB_OUTPUT)
       python engine/build/ci_cache.py prune --repository <owner/name> --keep-run <run id>
Needs the GitHub CLI and `GH_TOKEN` with `actions: write` (to delete old caches).
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path
from typing import Callable

from ci_release import gh
from ci_state import volumes as volumes_in
from common import Pins, log

PREFIX = "build-cache-"
TRIES = 3


def cache_name(pins: Pins) -> str:
    """The artifact a build with these pins can start from."""
    return f"{PREFIX}{pins.chromium}-{pins.ungoogled[:8]}-{pins.ungoogled_windows[:8]}"


def artifacts(repository: str, name: str | None = None, run: Callable = gh) -> list[dict]:
    """The live artifacts of the repository (those of `name` when given), newest first."""
    query = f"repos/{repository}/actions/artifacts?per_page=100" + (f"&name={name}" if name else "")
    listed = json.loads(run("api", query).stdout or "{}").get("artifacts", [])
    live = [item for item in listed if not item.get("expired")]
    return sorted(live, key=lambda item: item["created_at"], reverse=True)


def with_tries(action: Callable[[], object], what: str) -> None:
    """Runs a transfer up to `TRIES` times: a download of gigabytes does break now and then."""
    for attempt in range(1, TRIES + 1):
        try:
            action()
            return
        except Exception as problem:  # noqa: BLE001  (any failure of the transfer is tried again)
            log(f"{what}: try {attempt} of {TRIES} failed: {problem}")
    raise SystemExit(f"{what} failed {TRIES} times")


def fetch(repository: str, out: Path, pins: Pins | None = None, run: Callable = gh) -> bool:
    """Downloads the cache for these pins into `out`; True when there was one and it came whole."""
    pins = pins or Pins.read()
    name = cache_name(pins)
    found = artifacts(repository, name, run)
    if not found:
        log(f"no build cache named {name}")
        return False
    run_id = found[0]["workflow_run"]["id"]
    out.mkdir(parents=True, exist_ok=True)
    with_tries(lambda: run("run", "download", str(run_id), "--repo", repository, "-n", name, "-D", str(out)),
               "downloading the build cache")
    parts = volumes_in(out)
    if not parts:
        log("the downloaded build cache holds no volumes: not used")
        return False
    log(f"build cache of run {run_id}: {len(parts)} volumes, {sum(p.stat().st_size for p in parts) / 2**30:.1f} GiB")
    return True


def prune(repository: str, keep_run: int, run: Callable = gh) -> int:
    """Deletes every build cache except the ones of run `keep_run` (the one just made); returns how many."""
    stale = [item for item in artifacts(repository, None, run)
             if item["name"].startswith(PREFIX) and item["workflow_run"]["id"] != keep_run]
    for item in stale:
        run("api", "-X", "DELETE", f"repos/{repository}/actions/artifacts/{item['id']}", check=False)
    log(f"{len(stale)} older build caches deleted")
    return len(stale)


def write_output(name: str, value: str) -> None:
    target = os.environ.get("GITHUB_OUTPUT")
    if target:
        with open(target, "a", encoding="utf-8") as stream:
            stream.write(f"{name}={value}\n")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("name")
    load = commands.add_parser("fetch")
    load.add_argument("--out", type=Path, required=True)
    clean = commands.add_parser("prune")
    clean.add_argument("--keep-run", type=int, required=True)
    for step in (load, clean):
        step.add_argument("--repository", required=True)
    args = parser.parse_args(argv)
    if args.command == "name":
        print(cache_name(Pins.read()))
    elif args.command == "fetch":
        write_output("found", str(fetch(args.repository, args.out)).lower())
    else:
        prune(args.repository, args.keep_run)
    return 0


if __name__ == "__main__":
    sys.exit(main())
