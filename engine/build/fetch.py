"""Fetches the sources of the pinned engine: the Chromium source tarball (SHA-256 checked, resumable), ungoogled-chromium
and ungoogled-chromium-windows at their pinned commits, unpacks the tarball into `<root>/<version>/src` and adds the
optimisation profile Google builds the same Chrome with (the tarball holds the one for Linux only).

Every step is skipped when its result is already there, so the script may be run again at any time.

Usage: python engine/build/fetch.py [--root <work root>]
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import shutil
import subprocess
import urllib.request
from pathlib import Path

from common import (UNGOOGLED_URL, UNGOOGLED_WINDOWS_URL, Layout, Pins, layout_for, log, read_json, remove_tree,
                    run, sha256_file, write_json)

TARBALL_URL = "https://commondatastorage.googleapis.com/chromium-browser-official/chromium-{v}-lite.tar.xz"
PROFILE_URL = "https://storage.googleapis.com/chromium-optimization-profiles/pgo_profiles/{name}"
# The last commit the profile was recorded at follows the SHA-1 of the file.
PROFILE_NAME = re.compile(r"chrome-win64-\d+-\d+-(?P<sha1>[0-9a-f]{40})-[0-9a-f]{40}\.profdata")


def download(url: str, target: Path, chunk: int = 1 << 20) -> None:
    """Downloads `url` to `target`, resuming a partial `<target>.part`."""
    if target.exists():
        return
    part = target.with_name(target.name + ".part")
    start = part.stat().st_size if part.exists() else 0
    request = urllib.request.Request(url, headers={"Range": f"bytes={start}-"} if start else {})
    with urllib.request.urlopen(request) as response:
        mode = "ab" if start and response.status == 206 else "wb"
        with part.open(mode) as stream:
            while block := response.read(chunk):
                stream.write(block)
    os.replace(part, target)


def expected_sha256(hashes_text: str, file_name: str) -> str:
    """The SHA-256 of `file_name` in a Chromium `.hashes` file."""
    for line in hashes_text.splitlines():
        parts = line.split()
        if len(parts) == 3 and parts[0] == "sha256" and parts[2] == file_name:
            return parts[1]
    raise SystemExit(f"no sha256 for {file_name} in the hashes file")


def fetch_tarball(layout: Layout, version: str) -> Path:
    url = TARBALL_URL.format(v=version)
    target = layout.downloads / url.rsplit("/", 1)[1]
    layout.downloads.mkdir(parents=True, exist_ok=True)
    with urllib.request.urlopen(url + ".hashes") as response:
        sha256 = expected_sha256(response.read().decode("utf-8"), target.name)
    log(f"source tarball {target.name}")
    download(url, target)
    if sha256_file(target) != sha256:
        target.unlink()
        raise SystemExit(f"{target.name}: SHA-256 mismatch; the file was removed, run again")
    return target


def fetch_repo(path: Path, url: str, commit: str) -> None:
    """A shallow checkout of `commit`; nothing happens when it is already checked out, and an existing checkout
    fetches the new commit in place (a new Chromium version moves the pins)."""
    head = subprocess.run(["git", "-C", str(path), "rev-parse", "HEAD"], capture_output=True, text=True)
    if head.returncode == 0 and head.stdout.strip() == commit:
        return
    if head.returncode != 0 or not (path / ".git" / "HEAD").exists():
        remove_tree(path)
        run(["git", "init", "-q", path])
        run(["git", "-C", path, "remote", "add", "origin", url])
    run(["git", "-C", path, "fetch", "-q", "--depth", "1", "origin", commit])
    run(["git", "-C", path, "checkout", "-q", "--force", "FETCH_HEAD"])


def seven_zip() -> str:
    found = shutil.which("7z") or shutil.which("7z.exe")
    default = Path(os.environ.get("ProgramFiles", r"C:\Program Files")) / "7-Zip" / "7z.exe"
    if found:
        return found
    if default.exists():
        return str(default)
    raise SystemExit("7-Zip is needed to unpack the tarball (7z.exe)")


def extract(layout: Layout, tarball: Path, version: str) -> None:
    """Unpacks the tarball into a temporary folder and renames it to `src` (links in node_modules are skipped)."""
    marker = layout.state / "fetched.json"
    if layout.src.exists() and (read_json(marker) or {}).get("version") == version:
        return
    staging = layout.src.parent / "extract-tmp"
    if staging.exists():
        shutil.rmtree(staging)
    staging.mkdir(parents=True)
    log(f"unpacking {tarball.name} (several minutes)")
    unpack = subprocess.Popen([seven_zip(), "x", "-so", str(tarball)], stdout=subprocess.PIPE)
    subprocess.run([seven_zip(), "x", "-si", "-ttar", "-aoa", "-bd", f"-o{staging}"], stdin=unpack.stdout,
                   stdout=subprocess.DEVNULL, check=False)
    unpack.wait()
    os.replace(staging / f"chromium-{version}", layout.src)
    shutil.rmtree(staging, ignore_errors=True)
    write_json(marker, {"version": version, "tarball": tarball.name})


def fetch_profile(layout: Layout) -> Path:
    """The optimisation profile (PGO) named by the sources. An engine built without it is slower than Chrome: a person
    feels it, and a page can measure it."""
    build = layout.src / "chrome" / "build"
    name = (build / "win64.pgo.txt").read_text(encoding="utf-8").strip()
    parts = PROFILE_NAME.fullmatch(name)
    if parts is None:
        raise SystemExit(f"win64.pgo.txt: not a profile name: {name!r}")
    target = build / "pgo_profiles" / name
    target.parent.mkdir(parents=True, exist_ok=True)
    log(f"optimisation profile {name}")
    download(PROFILE_URL.format(name=name), target)
    with target.open("rb") as stream:
        sha1 = hashlib.file_digest(stream, "sha1").hexdigest()
    if sha1 != parts["sha1"]:
        target.unlink()
        raise SystemExit(f"{name}: SHA-1 mismatch; the file was removed, run again")
    return target


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", help="engine work root")
    args = parser.parse_args(argv)
    pins = Pins.read()
    layout = layout_for(args.root)
    fetch_repo(layout.ungoogled, UNGOOGLED_URL, pins.ungoogled)
    fetch_repo(layout.ungoogled_windows, UNGOOGLED_WINDOWS_URL, pins.ungoogled_windows)
    extract(layout, fetch_tarball(layout, pins.chromium), pins.chromium)
    fetch_profile(layout)
    log(f"sources ready: {layout.src}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
