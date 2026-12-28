"""Google Chrome itself to compare the engine with, the browser people have: `chrome_for_testing.py` gives a build of
the same source without Google's branding, and what only the branding switches on (the built-in keys of sites,
PlayReady) is missing there as it is in any Chromium. It is asked for as Google's updater asks: the installer of the
version, or of the newest one of the same build, unpacked and never installed. Google gives out no older builds.

Usage: python engine/build/google_chrome.py --version <version> --out <folder>      (prints the path of chrome.exe)
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import lzma
import shutil
import struct
import subprocess
import sys
import urllib.request
import uuid
import zipfile
from pathlib import Path

from drift_tree import download

SERVER = "https://update.googleapis.com/service/update2/json"
STABLE = "{8A69D345-D564-463C-AFF1-A69D9E530F96}"
GUARD = ")]}'"   # what the server puts before its JSON
ARCHIVE = b"7z\xbc\xaf\x27\x1c"
SEVEN_ZIP = ("7z", "C:/Program Files/7-Zip/7z.exe")
# Every app container may read the program, as after an installation: without it Windows' protected media does not start.
CONTAINERS = ("*S-1-15-2-1:(OI)(CI)(RX)", "*S-1-15-2-2:(OI)(CI)(RX)")


def question(version: str) -> dict:
    """The updater's question for the newest installer whose version begins with `version`."""
    app = {"appid": STABLE, "ap": "x64-stable-statsdef_1", "enabled": True, "version": "0.0.0.0",
           "updatecheck": {"targetversionprefix": version}}
    computer = {"arch": "x86_64", "platform": "Windows", "version": "10.0.26200.1"}
    return {"request": {
        "@os": "win", "@updater": "updater", "acceptformat": "crx3,download,run,xz", "arch": "x64", "dedup": "cr",
        "protocol": "4.0", "ismachine": True, "os": computer, "prodversion": version, "updaterversion": version,
        "requestid": f"{{{uuid.uuid4()}}}", "sessionid": f"{{{uuid.uuid4()}}}", "apps": [app]}}


def offered(answer: str) -> tuple[str, list[str], str] | None:
    """Version, addresses and SHA-256 of the packed installer in the server's answer; None when it has none."""
    check = json.loads(answer.removeprefix(GUARD))["response"]["apps"][0]["updatecheck"]
    for pipeline in check.get("pipelines", []):
        steps = {step["type"]: step for step in pipeline["operations"]}
        if set(steps) == {"download", "xz", "crx3"}:
            urls = [entry["url"] for entry in steps["download"]["urls"]]
            secure = [url for url in urls if url.startswith("https://")]
            return check["nextversion"], secure, steps["download"]["out"]["sha256"]
    return None


def asked(version: str) -> tuple[str, list[str], str]:
    """The version itself, or the newest of the same build."""
    for prefix in (version, version.rpartition(".")[0] + "."):
        body = json.dumps(question(prefix)).encode()
        request = urllib.request.Request(SERVER, body, {"Content-Type": "application/json"})
        with urllib.request.urlopen(request, timeout=60) as response:
            if found := offered(response.read().decode("utf-8")):
                return found
    raise ValueError(f"Google gives out no Chrome {version} (any more)")


def installer(package: bytes) -> bytes:
    """The installer in a CRX3 package: a header of the length it names, then a zip."""
    if package[:4] != b"Cr24":
        raise ValueError("not a package of Google's updater")
    header = struct.unpack("<I", package[8:12])[0]
    with zipfile.ZipFile(io.BytesIO(package[12 + header:])) as archive:
        name = next(name for name in archive.namelist() if name.endswith(".exe"))
        return archive.read(name)


def unpack(archive: Path, folder: Path) -> None:
    tool = next(filter(None, map(shutil.which, SEVEN_ZIP)), None)
    if not tool:
        raise FileNotFoundError("7-Zip is needed to unpack Chrome's installer")
    subprocess.run([tool, "x", "-y", "-bso0", "-bsp0", f"-o{folder}", str(archive)], check=True)


def archives(folder: Path) -> list[Path]:
    """The 7z archives below `folder`, the largest first; versions of 7-Zip name and place them differently."""
    found = []
    for path in folder.rglob("*"):
        if path.is_file():
            with path.open("rb") as file:
                found += [path] if file.read(len(ARCHIVE)) == ARCHIVE else []
    return sorted(found, key=lambda path: path.stat().st_size, reverse=True)


def fetch(version: str, folder: Path) -> Path:
    """chrome.exe of this version, or of the newest one of its build, below `folder`; downloaded once."""
    found, urls, sha256 = asked(version)
    own = folder / f"google-{found}"
    exe = own / "Chrome-bin" / "chrome.exe"
    if exe.exists():
        return exe
    packed = next(filter(None, map(download, urls)), b"")
    if hashlib.sha256(packed).hexdigest() != sha256:
        raise ValueError(f"the installer of Chrome {found} did not arrive whole")
    own.mkdir(parents=True, exist_ok=True)
    setup = own / "installer.exe"
    setup.write_bytes(installer(lzma.decompress(packed)))
    unpack(setup, own)
    setup.unlink()
    while not exe.exists():
        inner = next(iter(archives(own)), None)
        if not inner:
            raise ValueError(f"no Chrome in its installer: {sorted(path.name for path in own.rglob('*'))[:20]}")
        unpack(inner, own)
        inner.unlink()
    subprocess.run(["icacls", str(own), "/grant", *CONTAINERS, "/T", "/Q"], check=True, stdout=subprocess.DEVNULL)
    return exe


def version_of(exe: Path) -> str:
    """The version of an unpacked Google Chrome: the folder beside its chrome.exe."""
    names = [path.name for path in exe.parent.iterdir() if path.is_dir() and path.name.count(".") == 3]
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
