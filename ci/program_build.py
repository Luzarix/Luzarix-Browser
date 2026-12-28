"""Builds the installer of the program: the service's programs, the manager around them (NSIS, `docs/development/installer.md`), and
next to it `latest.json`, the update manifest that Tauri's updater reads, when a release seed is at hand.

Usage: python ci/program_build.py --out <folder> [--repository <owner/name>] [--debug] [--endpoint <URL>]
The seed comes from `LB_RELEASE_SEED` (base64). Without it the program is built with no update key and looks for no
updates. `--endpoint` is for the trial of an update (`ci/program_try.py`): where its programs look for `latest.json`,
over plain HTTP too.
"""

from __future__ import annotations

import argparse
import base64
import json
import os
import shutil
import subprocess
import sys
import tempfile
from datetime import UTC, datetime
from pathlib import Path

import program_key
import program_libraries
import program_version
from program_version import REPO

PROGRAMS = ("lbd", "lbctl", "lb-mcp")
TRIPLE = "x86_64-pc-windows-msvc"
PLATFORM = "windows-x86_64"
SEED_VARIABLE = "LB_RELEASE_SEED"
MANIFEST = "latest.json"
MANAGER = REPO / "apps" / "manager"


def installer_name(version: str) -> str:
    return f"luzarix-browser-{version}-{PLATFORM}-setup.exe"


def release_url(repository: str, version: str) -> str:
    return f"https://github.com/{repository}/releases/download/program-{version}/{installer_name(version)}"


def settings(public: str | None, endpoint: str | None) -> dict:
    """What this build adds to `tauri.conf.json`."""
    updater: dict = {}
    if public:
        updater["pubkey"] = public
    if endpoint:
        updater |= {"endpoints": [endpoint], "dangerousInsecureTransportProtocol": True}
    return {"plugins": {"updater": updater}}


def manifest(version: str, url: str, signature: str, notes: str, at: datetime) -> dict:
    return {"version": version, "notes": notes, "pub_date": at.strftime("%Y-%m-%dT%H:%M:%SZ"),
            "platforms": {PLATFORM: {"signature": signature, "url": url}}}


def built(folder: Path, debug: bool) -> Path:
    """Where cargo puts what it builds in the workspace `folder`."""
    text = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=folder, check=True,
                          capture_output=True, encoding="utf-8").stdout
    return Path(json.loads(text)["target_directory"]) / ("debug" if debug else "release")


def build_programs(debug: bool) -> None:
    packages = [part for name in PROGRAMS for part in ("-p", name)]
    subprocess.run(["cargo", "build", "--locked", *([] if debug else ["--release"]), *packages], cwd=REPO / "service",
                   check=True)
    target = MANAGER / "src-tauri" / "programs"
    target.mkdir(exist_ok=True)
    programs = [built(REPO / "service", debug) / f"{name}.exe" for name in PROGRAMS]
    program_libraries.check(programs)
    for program in programs:
        shutil.copyfile(program, target / f"{program.stem}-{TRIPLE}.exe")


def build_installer(configuration: dict, debug: bool) -> Path:
    bundle = built(MANAGER / "src-tauri", debug) / "bundle" / "nsis"
    shutil.rmtree(bundle, ignore_errors=True)
    with tempfile.TemporaryDirectory() as folder:
        extra = Path(folder) / "build.conf.json"
        extra.write_text(json.dumps(configuration), encoding="utf-8")
        command = ["npx.cmd" if os.name == "nt" else "npx", "tauri", "build", "--ci", "--bundles", "nsis",
                   "--config", "src-tauri/tauri.bundle.conf.json", "--config", str(extra)]
        subprocess.run([*command, *(["--debug"] if debug else []), "--", "--locked"], cwd=MANAGER, check=True)
    program_libraries.check([built(MANAGER / "src-tauri", debug) / "luzarix-browser-manager.exe"])
    found = list(bundle.glob("*-setup.exe"))
    if len(found) != 1:
        raise SystemExit(f"expected one installer in {bundle}, found {len(found)}")
    return found[0]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--repository", default="Luzarix/Luzarix-Browser")
    parser.add_argument("--notes", default="")
    parser.add_argument("--debug", action="store_true")
    parser.add_argument("--endpoint")
    args = parser.parse_args()
    version = program_version.version()
    seed = os.environ.pop(SEED_VARIABLE, "").strip()   # not for the tools started below
    key = program_key.update_key(base64.b64decode(seed)) if seed else None
    build_programs(args.debug)
    configuration = settings(program_key.public_text(key) if key else None, args.endpoint)
    installer = build_installer(configuration, args.debug)
    args.out.mkdir(parents=True, exist_ok=True)
    target = args.out / installer_name(version)
    shutil.copyfile(installer, target)
    if key:
        signature = program_key.signature_text(key, target.read_bytes(), target.name, version)
        url = args.endpoint.rsplit("/", 1)[0] + f"/{target.name}" if args.endpoint else \
            release_url(args.repository, version)
        content = manifest(version, url, signature, args.notes, datetime.now(UTC))
        (args.out / MANIFEST).write_text(json.dumps(content, indent=2), encoding="utf-8")
    print(f"{target.name}: {target.stat().st_size / 1e6:.1f} MB, " + ("signed" if key else "without an update key"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
