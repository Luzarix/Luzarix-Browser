"""Publishes the program on GitHub: the release `program-<version>` with its installer, then `latest.json` in the rolling
release `program-channel`, which installed programs ask for updates. A version below 1.0.0 is marked as a pre-release.

Usage: python ci/program_release.py --folder <out of ci/program_build.py> --repository <owner/name> --commit <sha>
The text of the release is `docs/releases/<version>.md` when there is one. `--commit`: what the program was built from.
Needs the GitHub CLI (`gh`) and `GH_TOKEN` with write access to the repository's contents. Run by the workflow
`program-build` when `LB_PUBLISH_RELEASES` is `true` (`docs/ci.md`).
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

from program_build import MANIFEST, PLATFORM, installer_name, release_url
from program_version import REPO

CHANNEL_TAG = "program-channel"


def gh(*arguments: str, check: bool = True) -> int:
    return subprocess.run(["gh", *arguments], check=check).returncode


def ready(folder: Path, repository: str) -> tuple[str, Path]:
    """The version and the installer of a folder whose manifest announces exactly that release."""
    path = folder / MANIFEST
    if not path.exists():
        raise SystemExit("no latest.json: the program was built without the release seed")
    manifest = json.loads(path.read_text(encoding="utf-8"))
    version = manifest["version"]
    installer = folder / installer_name(version)
    if manifest["platforms"][PLATFORM]["url"] != release_url(repository, version) or not installer.exists():
        raise SystemExit("latest.json does not announce this release")
    return version, installer


def publish(folder: Path, repository: str, commit: str, texts: Path = REPO / "docs" / "releases") -> None:
    version, installer = ready(folder, repository)
    notes = texts / f"{version}.md"
    text = ["--notes-file", str(notes)] if notes.exists() else ["--notes", f"Luzarix Browser {version}"]
    mark = "--prerelease" if version.startswith("0.") else "--latest"
    gh("release", "create", f"program-{version}", str(installer), "--repo", repository, "--target", commit, mark,
       "--title", f"Luzarix Browser {version}", *text)
    manifest = str(folder / MANIFEST)
    if gh("release", "view", CHANNEL_TAG, "--repo", repository, "--json", "tagName", check=False) == 0:
        gh("release", "upload", CHANNEL_TAG, manifest, "--repo", repository, "--clobber")
    else:
        gh("release", "create", CHANNEL_TAG, manifest, "--repo", repository, "--latest=false", "--title",
           "Program channel", "--notes", "What installed copies of Luzarix Browser ask for updates.")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--folder", type=Path, required=True)
    parser.add_argument("--repository", required=True)
    parser.add_argument("--commit", required=True)
    args = parser.parse_args()
    publish(args.folder, args.repository, args.commit)
    return 0


if __name__ == "__main__":
    sys.exit(main())
