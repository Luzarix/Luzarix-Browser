"""The pure rules of an engine release on GitHub (`docs/engines.md`, plan §13.5): names of tags and URLs, the next
Luzarix build number of a Chromium version, the channel list, and the hash of everything that makes an engine (the
series, the component, the build arguments and the pins), by which the nightly run knows that a new build is due.
"""

from __future__ import annotations

import hashlib
import re
from pathlib import Path

CHANNEL_TAG = "engine-channel"
CHANNEL_FILE = "channel.json"
MAX_MANIFESTS = 64   # what the service reads of a channel
INPUTS_LABEL = "Engine-Inputs:"
INPUT_PATHS = ("CHROMIUM_VERSION", "UNGOOGLED_COMMIT", "UNGOOGLED_WINDOWS_COMMIT", "patches", "src", "build/gn_args",
               "profile-files.json")
TAG = re.compile(r"^engine-(?P<version>\d+(?:\.\d+){3})-lb(?P<build>\d+)$")


def release_tag(version: str, build: int) -> str:
    return f"engine-{version}-lb{build}"


def manifest_name(version: str, build: int) -> str:
    return f"engine-{version}-lb{build}.json"


def asset_base(repository: str, version: str, build: int) -> str:
    """Where the assets of one release are downloaded from (GitHub redirects to its storage; the service follows)."""
    return f"https://github.com/{repository}/releases/download/{release_tag(version, build)}"


def channel_url(repository: str) -> str:
    return f"https://github.com/{repository}/releases/download/{CHANNEL_TAG}/{CHANNEL_FILE}"


def next_build(version: str, tags: list[str]) -> int:
    """One more than the highest build of `version` among the release tags (1 for a version never released)."""
    builds = [int(m["build"]) for m in map(TAG.match, tags) if m and m["version"] == version]
    return max(builds, default=0) + 1


def version_key(tag: str) -> tuple[int, ...]:
    found = TAG.match(tag)
    return tuple(int(part) for part in found["version"].split(".")) + (int(found["build"]),) if found else ()


def channel_with(existing: dict | None, repository: str, version: str, build: int) -> dict:
    """The channel list with the new release first, the newest releases only (the service reads at most 64)."""
    own = asset_base(repository, version, build) + "/" + manifest_name(version, build)
    urls = [own] + [url for url in (existing or {}).get("manifests", []) if url != own]

    def newest(url: str) -> tuple[int, ...]:
        return version_key(url.rsplit("/", 2)[-2]) if "/" in url else ()

    return {**(existing or {}), "format": "lbe/1",
            "manifests": sorted(urls, key=newest, reverse=True)[:MAX_MANIFESTS]}


def channel_without(existing: dict, version: str, build: int, reason: str) -> dict:
    """The channel list with a release taken back: it stays listed, and the service moves no profile to it any more."""
    if not any(url.endswith("/" + manifest_name(version, build)) for url in existing.get("manifests", [])):
        raise SystemExit(f"the channel lists no {release_tag(version, build)}")
    others = [entry for entry in existing.get("withdrawn", [])
              if (entry["version"], entry["build"]) != (version, build)]
    return {**existing, "withdrawn": [*others, {"version": version, "build": build, "reason": reason}]}


def inputs_hash(engine: Path) -> str:
    """SHA-256 over the names and bytes of the files an engine is made of (line endings do not count)."""
    digest = hashlib.sha256()
    for name in INPUT_PATHS:
        base = engine / name
        files = sorted(p for p in base.rglob("*") if p.is_file()) if base.is_dir() else [base]
        for path in files:
            digest.update(path.relative_to(engine).as_posix().encode("utf-8") + b"\0")
            digest.update(path.read_bytes().replace(b"\r\n", b"\n") + b"\0")
    return digest.hexdigest()


def inputs_in(notes: str) -> str | None:
    """The `Engine-Inputs:` hash a release's notes carry."""
    found = re.search(rf"^{re.escape(INPUTS_LABEL)}\s*([0-9a-f]{{64}})\s*$", notes, re.MULTILINE)
    return found[1] if found else None
