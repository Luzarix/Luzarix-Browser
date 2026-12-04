"""Downloads a released engine (for local tests of a CI build): reads its manifest, checks the signature, downloads the
engine zip, checks size and SHA-256, and unpacks it.

Usage: python engine/build/fetch_artifact.py <manifest url or path> --dest <folder>
                                             [--public-key <base64>] [--allow-unsigned]
"""

from __future__ import annotations

import argparse
import base64
import json
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

from common import log, sha256_file
from signing import verify


def as_url(location: str) -> str:
    return location if "://" in location else Path(location).resolve().as_uri()


def read_manifest(url: str, trusted_key: bytes | None, allow_unsigned: bool) -> dict:
    with urllib.request.urlopen(url) as response:
        manifest = json.loads(response.read().decode("utf-8"))
    if manifest.get("format") != "lbe/1":
        raise SystemExit("not an lbe/1 engine manifest")
    if not verify(manifest, trusted_key) and not allow_unsigned:
        raise SystemExit("the manifest signature is not valid (or not from the trusted key)")
    return manifest


def download_asset(manifest_url: str, manifest: dict, kind: str, dest: Path) -> Path:
    """Downloads the asset of `kind` next to `dest` and checks its size and SHA-256."""
    entry = next((a for a in manifest["assets"] if a["kind"] == kind), None)
    if entry is None:
        raise SystemExit(f"the release has no {kind} asset")
    url = entry["url"]
    if manifest_url.startswith("file:"):
        folder = Path(urllib.request.url2pathname(urllib.parse.urlparse(manifest_url).path)).parent
        if (folder / entry["name"]).exists():
            url = (folder / entry["name"]).as_uri()
    dest.mkdir(parents=True, exist_ok=True)
    target = dest / entry["name"]
    urllib.request.urlretrieve(url, target)
    if target.stat().st_size != entry["size"] or sha256_file(target) != entry["sha256"]:
        target.unlink()
        raise SystemExit(f"{entry['name']}: size or SHA-256 does not match the manifest")
    return target


def unpack(archive: Path, target: Path) -> Path:
    with zipfile.ZipFile(archive) as zipped:
        for name in zipped.namelist():
            if name.startswith(("/", "\\")) or ".." in Path(name).parts or ":" in name:
                raise SystemExit(f"unsafe path in {archive.name}: {name}")
        zipped.extractall(target)
    return target


def fetch(location: str, dest: Path, trusted_key: bytes | None = None, allow_unsigned: bool = False) -> Path:
    url = as_url(location)
    manifest = read_manifest(url, trusted_key, allow_unsigned)
    archive = download_asset(url, manifest, "engine", dest / "downloads")
    folder = dest / f"{manifest['version']}-lb{manifest['build']}"
    unpack(archive, folder)
    log(f"engine {manifest['version']}-lb{manifest['build']} unpacked to {folder}")
    return folder


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("manifest")
    parser.add_argument("--dest", required=True)
    parser.add_argument("--public-key", help="trusted release key, base64")
    parser.add_argument("--allow-unsigned", action="store_true")
    args = parser.parse_args(argv)
    key = base64.b64decode(args.public_key) if args.public_key else None
    fetch(args.manifest, Path(args.dest), key, args.allow_unsigned)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
