"""Builds the installer of the program: the service's programs and the manager around them (NSIS,
`docs/development/installer.md`).

Usage: python ci/program_build.py --out <folder> [--debug] [--release | --trial <URL>]
With `--release` the program looks for updates among the releases of the project; the installer is signed later
(`ci/release.py`). `--trial` is for the trial of an update (`ci/program_try.py`): the program looks for `updates.json`
at that address, over plain HTTP too, and the file is written beside the installer, signed with a key made of
`LB_RELEASE_SEED` (base64; one of the moment). Without either the program has no update key and looks for no updates.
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
from pathlib import Path

import program_key
import program_libraries
import program_version
from program_version import REPO

PROGRAMS = ("lbd", "lbctl", "lb-mcp")
TRIPLE = "x86_64-pc-windows-msvc"
PLATFORM = "windows-x86_64"
SEED_VARIABLE = "LB_RELEASE_SEED"
UPDATES = "updates.json"
MANAGER = REPO / "apps" / "manager"


def installer_name(version: str) -> str:
    return f"Luzarix-Browser-{version}-setup.exe"


def settings(public: bytes | None, endpoint: str | None) -> dict:
    """What this build adds to `tauri.conf.json`."""
    updater: dict = {}
    if public:
        updater["pubkey"] = program_key.public_text(public)
    if endpoint:
        updater |= {"endpoints": [endpoint], "dangerousInsecureTransportProtocol": True}
    return {"plugins": {"updater": updater}}


def trial_updates(installer: Path, version: str, endpoint: str, seed: bytes) -> dict:
    """What the trial's programs hear of the version."""
    signature = program_key.signature_text(program_key.update_key(seed), installer.read_bytes(), installer.name, version)
    url = f"{endpoint.rsplit('/', 1)[0]}/{installer.name}"
    return {"version": version, "platforms": {PLATFORM: {"signature": signature, "url": url}}}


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
    parser.add_argument("--debug", action="store_true")
    kind = parser.add_mutually_exclusive_group()
    kind.add_argument("--release", action="store_true")
    kind.add_argument("--trial", metavar="URL")
    args = parser.parse_args()
    version = program_version.version()
    public, seed = program_key.published_public() if args.release else None, b""
    if args.trial:
        seed = base64.b64decode(os.environ.pop(SEED_VARIABLE))   # not for the tools started below
        public = program_key.raw_public(program_key.update_key(seed))
    build_programs(args.debug)
    installer = build_installer(settings(public, args.trial), args.debug)
    args.out.mkdir(parents=True, exist_ok=True)
    target = args.out / installer_name(version)
    shutil.copyfile(installer, target)
    if args.trial:
        content = trial_updates(target, version, args.trial, seed)
        (args.out / UPDATES).write_text(json.dumps(content, indent=2), encoding="utf-8")
    print(f"{target.name}: {target.stat().st_size / 1e6:.1f} MB, {'with' if public else 'without'} an update key")
    return 0


if __name__ == "__main__":
    sys.exit(main())
