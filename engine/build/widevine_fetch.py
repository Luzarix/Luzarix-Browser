"""Google's Widevine CDM for the engine checks, fetched as the service fetches it (plan §16.4,
`lb-engine-store/src/widevine`): the update check of the component (protocol 3.1, JSON) under the updater name
`luzarix`, the CRX3 package checked against the SHA-256 the server names, its zip unpacked to `<folder>/<version>/`.
Other components of Google's update server (TranslateKit, its language packs) are fetched the same way by their id.

Usage: python engine/build/widevine_fetch.py <folder> [--chrome 159.0.8154.58]
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import platform
import re
import struct
import sys
import urllib.request
import zipfile
from pathlib import Path

APP_ID = "oimompecagnajdejgnnjijobebaeigek"
UPDATE_URL = "https://update.googleapis.com/service/update2/json"
VERSION = re.compile(r"^\d{1,6}(\.\d{1,6}){3}$")


def chrome_version(exe: Path) -> str:
    """The Chrome version of an engine: the `<version>.manifest` beside `chrome.exe`."""
    for manifest in exe.parent.glob("*.manifest"):
        if VERSION.match(manifest.stem):
            return manifest.stem
    raise SystemExit(f"no version manifest beside {exe}")


def installed(folder: Path) -> Path | None:
    """The newest whole CDM in `folder`: a version folder whose manifest names that version."""
    found = []
    for child in folder.glob("*") if folder.is_dir() else []:
        manifest = child / "manifest.json"
        if (VERSION.match(child.name) and manifest.is_file()
                and json.loads(manifest.read_text(encoding="utf-8")).get("version") == child.name):
            found.append(child)
    return max(found, key=lambda path: [int(part) for part in path.name.split(".")], default=None)


def request(chrome: str, app_id: str = APP_ID) -> dict:
    build = platform.version().split(".")[-1]
    return {"request": {"@os": "win", "@updater": "luzarix", "acceptformat": "crx3", "protocol": "3.1",
                        "arch": "x64", "nacl_arch": "x86-64", "dedup": "cr",
                        "prodversion": chrome, "updaterversion": chrome,
                        "os": {"arch": "x86_64", "platform": "Windows", "version": f"10.0.{build}"},
                        "app": [{"appid": app_id, "version": "0.0.0.0", "updatecheck": {}, "ping": {"r": -2}}]}}


def fetch(folder: Path, chrome: str, app_id: str = APP_ID) -> Path:
    """The CDM (or the component `app_id`) in `folder`, fetched when there is none; returns its version folder."""
    have = installed(folder)
    if have:
        return have
    agent = {"User-Agent": f"Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) "
                           f"Chrome/{chrome.split('.')[0]}.0.0.0 Safari/537.36"}
    asked = urllib.request.Request(UPDATE_URL, data=json.dumps(request(chrome, app_id)).encode(),
                                   headers={"Content-Type": "application/json", **agent})
    reply = urllib.request.urlopen(asked, timeout=60).read().decode()
    check = json.loads(reply[reply.index("{"):])["response"]["app"][0]["updatecheck"]
    if check.get("status") != "ok":
        raise SystemExit(f"the update server has no {app_id}: {check.get('status')}")
    manifest = check["manifest"]
    package = manifest["packages"]["package"][0]
    version = manifest["version"]
    if not VERSION.match(version):
        raise SystemExit(f"not a component version: {version!r}")
    bases = [url["codebase"] for url in check["urls"]["url"]]
    base = next((url for url in bases if url.startswith("https://")), bases[0])
    data = urllib.request.urlopen(urllib.request.Request(base + package["name"], headers=agent), timeout=300).read()
    if hashlib.sha256(data).hexdigest() != package["hash_sha256"].lower():
        raise SystemExit("the package's SHA-256 differs from the update server's")
    magic, crx_version, header = struct.unpack("<4sII", data[:12])
    if magic != b"Cr24" or crx_version != 3:
        raise SystemExit("the package is not a CRX3 file")
    zipfile.ZipFile(io.BytesIO(data[12 + header:])).extractall(folder / version)
    return folder / version


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("folder", type=Path)
    parser.add_argument("--chrome", default="159.0.8154.58")
    args = parser.parse_args(argv)
    print(fetch(args.folder, args.chrome))
    return 0


if __name__ == "__main__":
    sys.exit(main())
