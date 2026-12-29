"""The files of one release and what `updates.json` says about them (`docs/development/installer.md`,
`docs/reference/engines.md`): the program's update as Tauri's updater reads it, and in the member `engine` the signed
manifests of the engines on offer. Everything is signed here, and looked at here as an installed program would.
"""

from __future__ import annotations

import base64
import os
import shutil
import sys
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO / "engine" / "build"))

import ci_channel as channel  # noqa: E402
import ci_release as engine_release  # noqa: E402
import program_key  # noqa: E402
from ci_github import Release  # noqa: E402
from common import read_json, sha256_file, write_json  # noqa: E402
from program_build import PLATFORM, installer_name  # noqa: E402
from signing import verify  # noqa: E402

SCHEMA = REPO / "docs" / "reference" / "engines.schema.json"


@dataclass(frozen=True)
class Keys:
    """What a release is signed with, and which signatures count."""

    seed: bytes
    engines: tuple[bytes, ...]   # the public keys whose manifests count
    program: bytes               # the public key an installed program checks its update with


def release_keys(rehearsal: bool) -> Keys:
    """The release key; in a rehearsal a key of the moment signs, and what was published before counts too."""
    if rehearsal:
        seed = os.urandom(32)
        published = base64.b64decode(os.environ.get(engine_release.PUBLIC_VARIABLE, ""))
        trusted = (engine_release.public_key_of(seed), *([published] if published else []))
        return Keys(seed, trusted, program_key.raw_public(program_key.update_key(seed)))
    seed, public = engine_release.release_seed()
    if program_key.raw_public(program_key.update_key(seed)) != program_key.published_public():
        raise SystemExit("the release seed does not make the update key of the published versions (ci/program_key.py)")
    return Keys(seed, (public,), program_key.published_public())


def program_part(installer: Path, version: str, url: str, notes: str, seed: bytes) -> dict:
    """What Tauri's updater reads; it passes over members it does not know."""
    signature = program_key.signature_text(program_key.update_key(seed), installer.read_bytes(), installer.name, version)
    return {"version": version, "notes": notes, "pub_date": datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
            "platforms": {PLATFORM: {"signature": signature, "url": url}}}


def files_of_versions(listed: list[Release]) -> dict[str, str]:
    """Where the files of the published versions are: name to address."""
    return {asset.name: asset.url for release in listed if release.tag.startswith("v") and not release.draft
            for asset in release.assets}


def kept_engines(engine: dict | None, listed: list[Release], keys: Keys) -> dict | None:
    """The engines on offer until now. A manifest carries the addresses of its files under its signature: when they are
    in another release now, it is signed again with them, and one whose files are gone is no longer offered."""
    if not engine:
        return None
    files, manifests = files_of_versions(listed), []
    for manifest in engine["manifests"]:
        if not any(verify(manifest, key) for key in keys.engines):
            raise SystemExit(f"engine {manifest['version']} of the latest release has no valid signature")
        now = channel.placed(manifest, files)
        if now:
            manifests.append(manifest if now == manifest else engine_release.signed(now, keys.seed))
    return {**engine, "manifests": manifests}


def add_engine(engine: dict | None, package: Path, passed: dict, base: str, keys: Keys, out: Path) -> dict:
    """Puts the files of a checked package into the release and its signed manifest onto the list."""
    manifests = sorted(package.glob("engine-*-lb*.json"))
    if len(manifests) != 1:
        raise SystemExit(f"expected one manifest in {package}, found {len(manifests)}")
    manifest = read_json(manifests[0])
    if manifest["version"] != passed["version"]:
        raise SystemExit(f"the package holds engine {manifest['version']}, the checks were about {passed['version']}")
    files = {asset["name"]: f"{base}/{asset['name']}" for asset in manifest["assets"] if asset["kind"] != "file_map"}
    manifest = engine_release.released_now(channel.placed(manifest, files), passed["pace"])
    for name in files:
        shutil.move(package / name, out / name)
    source = {"commit": passed["commit"], "inputs": passed["inputs"]}
    return channel.engine_with(engine, engine_release.signed(manifest, keys.seed), source)


def write_updates(out: Path, program: dict, engine: dict) -> Path:
    path = out / channel.UPDATES_FILE
    write_json(path, {**program, "engine": engine})
    return path


def problems(out: Path, version: str, base: str, keys: Keys, listed: list[Release]) -> list[str]:
    """What an installed program would stumble over in the files of a release."""
    import jsonschema  # noqa: PLC0415

    updates, found = read_json(out / channel.UPDATES_FILE), []
    contract = {**read_json(SCHEMA)}
    validator = jsonschema.Draft202012Validator({"$defs": contract["$defs"], "$ref": "#/$defs/ReleaseUpdates"})
    found += [f"{channel.UPDATES_FILE}: {error.message[:200]}" for error in validator.iter_errors(updates)]
    program, installer = updates["platforms"][PLATFORM], out / installer_name(version)
    if (updates["version"], program["url"]) != (version, f"{base}/{installer.name}") or not installer.exists():
        found.append(f"{channel.UPDATES_FILE} does not announce this release")
    elif program_key.signed_version(keys.program, program["signature"], installer.read_bytes()) != version:
        found.append(f"the signature of {installer.name} does not hold for version {version}")
    released = {asset.url: asset for release in listed if not release.draft for asset in release.assets}
    for manifest in updates["engine"]["manifests"]:
        name = f"engine {manifest['version']}-lb{manifest['build']}"
        if not any(verify(manifest, key) for key in keys.engines):
            found.append(f"{name}: the signature does not hold")
        found += [f"{name}: {asset['name']} is not at {asset['url']}" for asset in manifest["assets"]
                  if not lies_there(asset, out, base, released)]
    taken_back = [(one["version"], one["build"]) for one in updates["engine"].get("withdrawn", [])]
    if all((one["version"], one["build"]) in taken_back for one in updates["engine"]["manifests"]):
        found.append("no engine is on offer that was not taken back")
    return found


def lies_there(asset: dict, out: Path, base: str, released: dict) -> bool:
    """Whether an engine's file is in this release or in an earlier one, with its size and hash."""
    here = out / asset["name"]
    if asset["url"] == f"{base}/{asset['name']}":
        return here.exists() and (here.stat().st_size, sha256_file(here)) == (asset["size"], asset["sha256"])
    there = released.get(asset["url"])
    return bool(there) and there.size == asset["size"] and there.digest in ("", f"sha256:{asset['sha256']}")
