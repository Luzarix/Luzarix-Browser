"""A Chrome of any version: "Chrome for Testing", the build Google gives out for automated tests, every version of it. It
is made from the same source as the Chrome of its version but without Google's branding, so what only Google Chrome does
is missing (`google_chrome.py` gives that one, of the newest version only).

Usage: python engine/build/chrome_for_testing.py --version <version> --out <folder>      (prints the path of chrome.exe)
"""

from __future__ import annotations

import argparse
import io
import json
import sys
import zipfile
from pathlib import Path

from drift_tree import download

STORE = "https://storage.googleapis.com/chrome-for-testing-public/{}/win64/chrome-win64.zip"
LISTED = "https://googlechromelabs.github.io/chrome-for-testing/known-good-versions.json"


def nearest(version: str, listed: list[str]) -> str:
    """The version itself, or the closest one of the same build (the first three numbers): a patch or two apart."""
    build, _, patch = version.rpartition(".")
    same = [int(other.rpartition(".")[2]) for other in listed if other.rpartition(".")[0] == build]
    if not same:
        raise ValueError(f"Google has no Chrome for Testing {build}")
    return f"{build}.{min(same, key=lambda other: (abs(other - int(patch)), -other))}"


def fetch(version: str, folder: Path) -> Path:
    """chrome.exe of this version below `folder`, downloaded once."""
    found = nearest(version, [entry["version"] for entry in json.loads(download(LISTED) or b"{}")["versions"]])
    exe = folder / found / "chrome-win64" / "chrome.exe"
    if not exe.exists():
        body = download(STORE.format(found))
        if body is None:
            raise ValueError(f"Chrome for Testing {found} has no build for 64-bit Windows")
        with zipfile.ZipFile(io.BytesIO(body)) as archive:
            archive.extractall(folder / found)
    return exe


def version_of(exe: Path) -> str:
    """The version of a Chrome or an engine: the name of the manifest beside its chrome.exe."""
    names = [path.stem for path in exe.parent.glob("*.manifest") if path.stem.count(".") == 3]
    if len(names) != 1:
        raise ValueError(f"no version beside {exe.name}")
    return names[0]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--version", required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    print(fetch(args.version, args.out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
