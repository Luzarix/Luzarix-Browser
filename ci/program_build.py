"""Builds the files people download: the installer (the service's programs and the manager around them, NSIS,
`docs/development/installer.md`) and the two archives without one (`ci/program_archives.py`).

Usage: python ci/program_build.py --out <folder> [--debug] [--release | --trial <URL>]
With `--release` the program looks for updates among the releases of the project; the files are signed later
(`ci/release.py`). `--trial` is for the trial of an update (`ci/program_try.py`): the program looks for `updates.json`
at that address, over plain HTTP too, and the file is written beside the others, signed with a key made of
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

import brand
import program_archives
import program_files
import program_key
import program_libraries
import program_version
from program_version import REPO

PROGRAMS = ("lbd", "lbctl", "lb-mcp")
TRIPLE = "x86_64-pc-windows-msvc"
SEED_VARIABLE = "LB_RELEASE_SEED"
UPDATES = "updates.json"
MANAGER = REPO / "apps" / "manager"
ICONS = MANAGER / "src-tauri" / "icons"


def settings(public: bytes | None, endpoint: str | None) -> dict:
    """What this build adds to `tauri.conf.json`."""
    updater: dict = {}
    if public:
        updater["pubkey"] = program_key.public_text(public)
    if endpoint:
        updater |= {"endpoints": [endpoint], "dangerousInsecureTransportProtocol": True}
    return {"plugins": {"updater": updater}}


def with_icons(configuration: dict, icons: Path) -> dict:
    """The same with the icons of `tauri.conf.json` taken from another folder that has the same files."""
    bundle = json.loads((ICONS.parent / "tauri.conf.json").read_text(encoding="utf-8"))["bundle"]
    nsis = bundle["windows"]["nsis"]
    own = {key: str(icons / Path(nsis[key]).name) for key in ("installerIcon", "uninstallerIcon")}
    pictures = [str(icons / Path(icon).name) for icon in bundle["icon"]]
    return configuration | {"bundle": {"icon": pictures, "windows": {"nsis": own}}}


def trial_updates(folder: Path, version: str, endpoint: str, seed: bytes) -> dict:
    """What the trial's programs hear of the version."""
    base = endpoint.rsplit("/", 1)[0]
    return {"version": version, "platforms": program_files.platforms(folder, version, base, seed)}


def built(folder: Path, debug: bool) -> Path:
    """Where cargo puts what it builds in the workspace `folder`."""
    text = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=folder, check=True,
                          capture_output=True, encoding="utf-8").stdout
    return Path(json.loads(text)["target_directory"]) / ("debug" if debug else "release")


def build_programs(debug: bool) -> list[Path]:
    packages = [part for name in PROGRAMS for part in ("-p", name)]
    subprocess.run(["cargo", "build", "--locked", *([] if debug else ["--release"]), *packages], cwd=REPO / "service",
                   check=True)
    target = MANAGER / "src-tauri" / "programs"
    target.mkdir(exist_ok=True)
    programs = [built(REPO / "service", debug) / f"{name}.exe" for name in PROGRAMS]
    program_libraries.check(programs)
    for program in programs:
        shutil.copyfile(program, target / f"{program.stem}-{TRIPLE}.exe")
    return programs


def build_installer(configuration: dict, icons: Path, debug: bool) -> tuple[Path, Path]:
    """The installer and the manager in it, both with these icons."""
    bundle = built(MANAGER / "src-tauri", debug) / "bundle" / "nsis"
    shutil.rmtree(bundle, ignore_errors=True)
    with tempfile.TemporaryDirectory() as folder:
        extra = Path(folder) / "build.conf.json"
        extra.write_text(json.dumps(with_icons(configuration, icons)), encoding="utf-8")
        command = ["npx.cmd" if os.name == "nt" else "npx", "tauri", "build", "--ci", "--bundles", "nsis",
                   "--config", "src-tauri/tauri.bundle.conf.json", "--config", str(extra)]
        subprocess.run([*command, *(["--debug"] if debug else []), "--", "--locked"], cwd=MANAGER, check=True,
                       env=os.environ | {"LB_ICONS": str(icons)})   # for the page (vite.config.ts)
    manager = built(MANAGER / "src-tauri", debug) / "luzarix-browser-manager.exe"
    program_libraries.check([manager])
    found = list(bundle.glob("*-setup.exe"))
    if len(found) != 1:
        raise SystemExit(f"expected one installer in {bundle}, found {len(found)}")
    return found[0], manager


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--debug", action="store_true")
    kind = parser.add_mutually_exclusive_group()
    kind.add_argument("--release", action="store_true")
    kind.add_argument("--trial", metavar="URL")
    args = parser.parse_args()
    version = program_version.version()
    icons = brand.icons("manager", brand.files(ICONS)) or ICONS
    public, seed = program_key.published_public() if args.release else None, b""
    if args.trial:
        seed = base64.b64decode(os.environ.pop(SEED_VARIABLE))   # not for the tools started below
        public = program_key.raw_public(program_key.update_key(seed))
    programs = build_programs(args.debug)
    installer, manager = build_installer(settings(public, args.trial), icons, args.debug)
    args.out.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(installer, args.out / program_files.installer_name(version))
    program_archives.build(args.out, version, manager, programs)
    if args.trial:
        content = trial_updates(args.out, version, args.trial, seed)
        (args.out / UPDATES).write_text(json.dumps(content, indent=2), encoding="utf-8")
    print(f"icons: {icons.relative_to(REPO).as_posix()}")
    for name in program_files.names(version):
        size = (args.out / name).stat().st_size / 1e6
        print(f"{name}: {size:.1f} MB, {'with' if public else 'without'} an update key")
    return 0


if __name__ == "__main__":
    sys.exit(main())
