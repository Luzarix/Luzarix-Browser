"""The finished build of the engine kept between builds, so that a change of our own code does not cost a day: the tree
of the last finished build (sources and build output, packed as `ci_state.py` packs it) lives as assets of the release
`build-cache`, and the next build that has the same Chromium and ungoogled-chromium pins starts from it; ninja then
rebuilds only what the changed patches and component files reach. A new Chromium version finds no usable cache and
builds from scratch, then replaces the cache.

The release holds `cache.json` (what the cache is for) and the volumes `state.zip.001`, `.002`, ... `cache.json` is
removed before a new cache is uploaded and written last, so a reader never sees a half-uploaded cache.

Usage: python engine/build/ci_cache.py fetch   --repository <owner/name> --out <folder>   (writes `found` to $GITHUB_OUTPUT)
       python engine/build/ci_cache.py publish --repository <owner/name> --volumes <folder> --sha <commit>
Needs the GitHub CLI and `GH_TOKEN` with write access to the repository's contents (to publish).
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import tempfile
from pathlib import Path
from typing import Callable

from ci_release import gh
from ci_state import volumes as volumes_in
from common import Pins, log

TAG = "build-cache"
MANIFEST = "cache.json"
PATTERN = "state.zip.*"
TRIES = 3


def manifest_for(pins: Pins, files: list[Path], sha: str) -> dict:
    """What the cache is for and what it consists of."""
    return {"chromium": pins.chromium, "ungoogled": pins.ungoogled, "ungoogled_windows": pins.ungoogled_windows,
            "built_from": sha, "volumes": [{"name": f.name, "size": f.stat().st_size} for f in files]}


def usable(manifest: dict, pins: Pins) -> bool:
    """A cache is for the same Chromium and the same ungoogled-chromium layers, and nothing else."""
    return (manifest.get("chromium") == pins.chromium and manifest.get("ungoogled") == pins.ungoogled
            and manifest.get("ungoogled_windows") == pins.ungoogled_windows and bool(manifest.get("volumes")))


def assets_of(repository: str, run: Callable = gh) -> dict[str, int] | None:
    """Name to size of the assets of the cache release; None when there is no such release."""
    done = run("release", "view", TAG, "--repo", repository, "--json", "assets", check=False)
    if done.returncode:
        return None
    return {asset["name"]: asset["size"] for asset in json.loads(done.stdout or "{}").get("assets", [])}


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
    """Downloads the cache into `out` when there is a usable one; True when it did."""
    pins = pins or Pins.read()
    assets = assets_of(repository, run)
    if not assets or MANIFEST not in assets:
        log("no build cache")
        return False
    with tempfile.TemporaryDirectory() as folder:
        run("release", "download", TAG, "--repo", repository, "--pattern", MANIFEST, "--dir", folder, "--clobber")
        manifest = json.loads((Path(folder) / MANIFEST).read_text(encoding="utf-8"))
    if not usable(manifest, pins):
        log(f"the build cache is for Chromium {manifest.get('chromium')}, not for {pins.chromium}: not used")
        return False
    wanted = {item["name"]: item["size"] for item in manifest["volumes"]}
    if any(assets.get(name) != size for name, size in wanted.items()):
        log("the build cache is incomplete: not used")
        return False
    out.mkdir(parents=True, exist_ok=True)
    with_tries(lambda: run("release", "download", TAG, "--repo", repository, "--pattern", PATTERN, "--dir", str(out),
                           "--clobber"), "downloading the build cache")
    on_disk = {path.name: path.stat().st_size for path in volumes_in(out)}
    if on_disk != wanted:
        log("the downloaded build cache does not match its list: not used")
        return False
    log(f"build cache of {manifest['built_from'][:7]}: {len(wanted)} volumes, {sum(wanted.values()) / 2**30:.1f} GiB")
    return True


def publish(repository: str, folder: Path, sha: str, pins: Pins | None = None, run: Callable = gh) -> None:
    """Replaces the cache with the volumes in `folder`."""
    pins = pins or Pins.read()
    files = volumes_in(folder)
    if not files:
        raise SystemExit(f"no state.zip volumes in {folder}")
    if run("release", "view", TAG, "--repo", repository, check=False).returncode:
        run("release", "create", TAG, "--repo", repository, "--title", "Build cache", "--prerelease", "--latest=false",
            "--notes", "The tree of the last finished engine build, for the next build to start from (ci_cache.py).")
    old = assets_of(repository, run) or {}
    for name in sorted(old, key=lambda n: n != MANIFEST):   # the manifest first: no reader trusts a cache being replaced
        run("release", "delete-asset", TAG, name, "--repo", repository, "--yes")
    for path in files:
        with_tries(lambda path=path: run("release", "upload", TAG, str(path), "--repo", repository, "--clobber"),
                   f"uploading {path.name}")
    manifest = Path(folder) / MANIFEST
    manifest.write_text(json.dumps(manifest_for(pins, files, sha), indent=1) + "\n", encoding="utf-8", newline="\n")
    with_tries(lambda: run("release", "upload", TAG, str(manifest), "--repo", repository, "--clobber"),
               "uploading the list of the cache")
    log(f"build cache published: {len(files)} volumes")


def write_output(name: str, value: str) -> None:
    target = os.environ.get("GITHUB_OUTPUT")
    if target:
        with open(target, "a", encoding="utf-8") as stream:
            stream.write(f"{name}={value}\n")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    load = commands.add_parser("fetch")
    load.add_argument("--out", type=Path, required=True)
    save = commands.add_parser("publish")
    save.add_argument("--volumes", type=Path, required=True)
    save.add_argument("--sha", required=True)
    for step in (load, save):
        step.add_argument("--repository", required=True)
    args = parser.parse_args(argv)
    if args.command == "fetch":
        write_output("found", str(fetch(args.repository, args.out)).lower())
    else:
        publish(args.repository, args.volumes, args.sha)
    return 0


if __name__ == "__main__":
    sys.exit(main())
