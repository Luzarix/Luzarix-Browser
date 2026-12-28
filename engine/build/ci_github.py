"""What the release pipeline asks of GitHub, through its command line `gh` (needs `GH_TOKEN`): the releases with their
files, and `updates.json` of the latest one, which every installed program reads.
"""

from __future__ import annotations

import json
import os
import subprocess
import tempfile
from dataclasses import dataclass
from pathlib import Path

from ci_channel import UPDATES_FILE


@dataclass(frozen=True)
class Asset:
    name: str
    size: int
    digest: str   # `sha256:<hex>`; empty for a file of the days before GitHub told it
    url: str
    state: str = "uploaded"


@dataclass(frozen=True)
class Release:
    tag: str
    draft: bool
    assets: tuple[Asset, ...] = ()


def gh(*arguments: str, check: bool = True) -> subprocess.CompletedProcess:
    done = subprocess.run(["gh", *arguments], capture_output=True, text=True, check=False, encoding="utf-8")
    if check and done.returncode:
        raise RuntimeError(f"gh {' '.join(arguments[:2])}: {(done.stderr or '').strip()[-1000:]}")
    return done


def releases(repository: str) -> list[Release]:
    """Every release of the repository, its drafts too (with a token that may write)."""
    pages = json.loads(gh("api", "--paginate", "--slurp", f"repos/{repository}/releases?per_page=100").stdout or "[]")
    return [Release(entry["tag_name"], entry["draft"], tuple(
        Asset(asset["name"], asset["size"], asset.get("digest") or "", asset["browser_download_url"], asset["state"])
        for asset in entry["assets"])) for page in pages for entry in page]


def latest_tag(repository: str, listed: list[Release]) -> str | None:
    """The tag of the release that is marked as the latest; `None` when nothing is published yet."""
    if all(release.draft for release in listed):
        return None
    return gh("api", f"repos/{repository}/releases/latest", "--jq", ".tag_name").stdout.strip()


def updates(repository: str, tag: str | None) -> dict | None:
    """`updates.json` of the release `tag`. One that is missing or cannot be read stops the run: made anew it would
    forget which engines were taken back."""
    if tag is None:
        return None
    with tempfile.TemporaryDirectory() as folder:
        gh("release", "download", tag, "--repo", repository, "--pattern", UPDATES_FILE, "--dir", folder, check=False)
        path = Path(folder) / UPDATES_FILE
        try:
            return json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            raise SystemExit(f"{UPDATES_FILE} of the release {tag} could not be read: nothing is changed") from None


def write_output(name: str, value: str) -> None:
    """Hands a value to the later steps of a workflow job."""
    target = os.environ.get("GITHUB_OUTPUT")
    if target:
        with open(target, "a", encoding="utf-8") as stream:
            stream.write(f"{name}={value}\n")
