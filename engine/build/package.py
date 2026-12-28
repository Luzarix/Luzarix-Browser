"""Packages a built engine: a reproducible zip of the files the browser needs, a separate symbols zip, the profile file
map, and the release manifest `lbe/1` (`docs/reference/engines.md`), signed when a key is given.

Usage: python engine/build/package.py [--root <work root>] [--config official] --build <n> --out <folder>
                                      [--signing-key <file with the 32-byte Ed25519 seed>]
                                      [--url-base <url> | --repository <owner/name>]
"""

from __future__ import annotations

import argparse
import base64
import shutil
import zipfile
from datetime import datetime, timezone
from pathlib import Path

from ci_channel import asset_base
from common import ENGINE, Pins, layout_for, log, sha256_file, ungoogled_utils, write_json
from signing import UNSIGNED, sign

ZIP_TIME = (1980, 1, 1, 0, 0, 0)
# Files of engine/resources/ and where the engine reads them beside chrome.exe (engine/resources/README.md).
RESOURCES = {"language_detection.tflite": "luzarix/language_detection.tflite",
             "MEIPreload/manifest.json": "MEIPreload/manifest.json",
             "MEIPreload/preloaded_data.pb": "MEIPreload/preloaded_data.pb"}
# Folders the build makes and Chromium's own list of files leaves out: Chrome downloads the dictionaries of hyphenation
# in its first hours, the engine downloads nothing.
BUILT_FOLDERS = ["hyphen-data"]
# A GitHub release holds files up to 2 GiB; the symbols are optional, so a larger archive of them is left out.
MAX_ASSET_BYTES = 2**31 - 2**20


def write_zip(base: Path, files: list[str], target: Path) -> None:
    """A zip with sorted entries and fixed times, so the same files give the same bytes."""
    with zipfile.ZipFile(target, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for rel in sorted(set(files)):
            info = zipfile.ZipInfo(rel, date_time=ZIP_TIME)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            archive.writestr(info, (base / rel).read_bytes())


def symbol_files(out_dir: Path, files: list[str]) -> list[str]:
    """The `.pdb` of every packaged executable and library that has one."""
    found = []
    for rel in files:
        if rel.endswith((".exe", ".dll")):
            pdb = rel + ".pdb" if (out_dir / (rel + ".pdb")).exists() else rel.rsplit(".", 1)[0] + ".pdb"
            if (out_dir / pdb).exists():
                found.append(pdb)
    return found


def asset(path: Path, kind: str, url_base: str) -> dict:
    return {"name": path.name, "kind": kind, "os": "windows", "arch": "x86_64", "size": path.stat().st_size,
            "sha256": sha256_file(path), "url": f"{url_base.rstrip('/')}/{path.name}"}


def package(out_dir: Path, files: list[str], dest: Path, version: str, build: int, url_base: str,
            signing_seed: bytes | None = None, min_service: str = "0.1.0") -> Path:
    """Writes the engine zip, the symbols zip, the file map and the manifest into `dest`; returns the manifest."""
    dest.mkdir(parents=True, exist_ok=True)
    name = f"luzarix-browser-engine-{version}-lb{build}-windows-x86_64"
    engine_zip = dest / f"{name}.zip"
    write_zip(out_dir, files, engine_zip)
    assets = [asset(engine_zip, "engine", url_base)]
    pdbs = symbol_files(out_dir, files)
    if pdbs:
        symbols_zip = dest / f"{name}-symbols.zip"
        write_zip(out_dir, pdbs, symbols_zip)
        if symbols_zip.stat().st_size > MAX_ASSET_BYTES:
            log(f"the symbols archive is {symbols_zip.stat().st_size / 2**30:.1f} GiB: left out of the release")
            symbols_zip.unlink()
        else:
            assets.append(asset(symbols_zip, "symbols", url_base))
    file_map = dest / f"profile-files-{version.split('.')[0]}.json"
    shutil.copy2(ENGINE / "profile-files.json", file_map)
    assets.append(asset(file_map, "file_map", url_base))
    manifest = {"format": "lbe/1", "version": version, "build": build,
                "released_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                "min_service": min_service, "assets": assets, "signature": UNSIGNED}
    if signing_seed is not None:
        manifest = sign(manifest, signing_seed)
    target = dest / f"engine-{version}-lb{build}.json"
    write_json(target, manifest)
    return target


def files_from_cfg(layout, out_dir: Path) -> list[str]:
    """Files of the Windows package by Chromium's FILES.cfg (ungoogled-chromium's `filescfg`)."""
    ungoogled_utils(layout)
    import filescfg  # noqa: PLC0415

    cfg = layout.src / "chrome" / "tools" / "build" / "win" / "FILES.cfg"
    return [p.as_posix() for p in filescfg.filescfg_generator(cfg, out_dir, "64bit")]


def resource_files(out_dir: Path) -> list[str]:
    """Copies the engine's own resources to their places in the build and names them for the package."""
    for source, place in RESOURCES.items():
        (out_dir / place).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ENGINE / "resources" / source, out_dir / place)
    return list(RESOURCES.values())


def built_folder_files(out_dir: Path) -> list[str]:
    files = []
    for folder in BUILT_FOLDERS:
        found = [p.relative_to(out_dir).as_posix() for p in (out_dir / folder).rglob("*") if p.is_file()]
        if not found:
            raise SystemExit(f"the build made no {folder}")
        files += found
    return files


def read_seed(path: str | None) -> bytes | None:
    if not path:
        return None
    raw = Path(path).read_bytes().strip()
    return raw if len(raw) == 32 else base64.b64decode(raw)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", help="engine work root")
    parser.add_argument("--config", default="official")
    parser.add_argument("--build", type=int, required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--signing-key")
    parser.add_argument("--url-base", default="https://example.invalid/releases")
    parser.add_argument("--repository", help="owner/name of the GitHub repository: the assets are then the ones of its "
                                             "release of this build (`--url-base` is ignored)")
    args = parser.parse_args(argv)
    layout = layout_for(args.root)
    out_dir = layout.out(args.config)
    version = Pins.read().chromium
    url_base = asset_base(args.repository, version, args.build) if args.repository else args.url_base
    files = files_from_cfg(layout, out_dir) + resource_files(out_dir) + built_folder_files(out_dir)
    manifest = package(out_dir, files, Path(args.out), version, args.build, url_base, read_seed(args.signing_key))
    log(f"manifest {manifest}" + ("" if args.signing_key else " (unsigned)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
