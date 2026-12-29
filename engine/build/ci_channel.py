"""The pure rules of an engine release on GitHub (`docs/reference/engines.md`): names of tags and URLs, the next
Luzarix build number of a Chromium version, the engine releases of `updates.json`, and the hash of everything that makes
an engine (the series, the component, the icons, the build arguments and the pins), by which the nightly run knows that a new build
is due.
"""

from __future__ import annotations

import hashlib
import re
from collections.abc import Iterable
from pathlib import Path

UPDATES_FILE = "updates.json"
MAX_MANIFESTS = 16   # how many engines stay on offer; the service reads up to 64
INPUT_PATHS = ("CHROMIUM_VERSION", "UNGOOGLED_COMMIT", "UNGOOGLED_WINDOWS_COMMIT", "patches", "src", "build/gn_args",
               "profile-files.json")
ICONS = "brand/engine"   # beside the engine's folder; a copy of the repository may lack it (`ci/brand.py`)
PACKAGE = re.compile(r"^luzarix-browser-engine-(?P<version>\d+(?:\.\d+){3})-lb(?P<build>\d+)-windows-x86_64\.zip$")


def package_name(version: str, build: int) -> str:
    return f"luzarix-browser-engine-{version}-lb{build}-windows-x86_64"


def release_tag(version: str) -> str:
    """The tag of the release of a version of the program."""
    return f"v{version}"


def asset_base(repository: str, version: str) -> str:
    """Where the files of one release are downloaded from (GitHub redirects to its storage; the service follows)."""
    return f"https://github.com/{repository}/releases/download/{release_tag(version)}"


def updates_url(repository: str) -> str:
    """The address installed programs ask: `updates.json` of the latest release."""
    return f"https://github.com/{repository}/releases/latest/download/{UPDATES_FILE}"


def next_build(version: str, names: Iterable[str]) -> int:
    """One more than the highest build of `version` among the files of the releases (1 for a version never released)."""
    builds = [int(m["build"]) for m in map(PACKAGE.match, names) if m and m["version"] == version]
    return max(builds, default=0) + 1


def key(manifest: dict) -> tuple[int, ...]:
    """The order of engines: the Chromium version, then the Luzarix build."""
    return (*(int(part) for part in manifest["version"].split(".")), manifest["build"])


def newest(engine: dict | None) -> dict | None:
    """The newest engine of the list."""
    return max((engine or {}).get("manifests", []), key=key, default=None)


def engine_with(engine: dict | None, manifest: dict, source: dict) -> dict:
    """The list with a new engine, the newest first. `source` says what it was built from (for the nightly run)."""
    others = [one for one in (engine or {}).get("manifests", []) if key(one) != key(manifest)]
    if len(others) != len((engine or {}).get("manifests", [])):
        raise SystemExit(f"engine {manifest['version']}-lb{manifest['build']} was released before")
    listed = sorted([manifest, *others], key=key, reverse=True)[:MAX_MANIFESTS]
    return {**(engine or {}), "format": "lbe/1", "manifests": listed, "source": source}


def engine_without(engine: dict, version: str, build: int, reason: str) -> dict:
    """The list with an engine taken back: it stays listed, and the service moves no profile to it any more."""
    if not any((one["version"], one["build"]) == (version, build) for one in engine["manifests"]):
        raise SystemExit(f"no engine {version}-lb{build} is on offer")
    others = [entry for entry in engine.get("withdrawn", [])
              if (entry["version"], entry["build"]) != (version, build)]
    return {**engine, "withdrawn": [*others, {"version": version, "build": build, "reason": reason}]}


def placed(manifest: dict, files: dict[str, str]) -> dict | None:
    """The manifest with the addresses its files have now (`files`: name to URL); one that is nowhere any more is left
    out, and without the engine itself nothing is left to offer."""
    assets = [{**asset, "url": files[asset["name"]]} for asset in manifest["assets"] if asset["name"] in files]
    return {**manifest, "assets": assets} if any(asset["kind"] == "engine" for asset in assets) else None


def inputs_hash(engine: Path) -> str:
    """SHA-256 over the names and bytes of the files an engine is made of (line endings do not count)."""
    digest = hashlib.sha256()
    icons = engine.parent / ICONS
    bases = [(engine, engine / name) for name in INPUT_PATHS] + ([(engine.parent, icons)] if icons.exists() else [])
    for root, base in bases:
        files = sorted(p for p in base.rglob("*") if p.is_file()) if base.is_dir() else [base]
        for path in files:
            digest.update(path.relative_to(root).as_posix().encode("utf-8") + b"\0")
            digest.update(path.read_bytes().replace(b"\r\n", b"\n") + b"\0")
    return digest.hexdigest()
