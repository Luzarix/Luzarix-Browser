"""The state of an unfinished CI build, carried from one job of the chain to the next: the Chromium tree with its
build output and the apply state (`<root>/<version>`), as a zip in volumes (a GitHub artifact holds files, not one
file of tens of gigabytes). A zip of stored-at-low-compression files keeps both packing and unpacking within minutes.

Usage: python engine/build/ci_state.py pack   --root <work root> --out <folder>
       python engine/build/ci_state.py unpack --root <work root> --from <folder>
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

from common import layout_for, log

ARCHIVE = "state.zip"
# Below GitHub's limits for one file of an artifact, and small enough to upload in parallel.
VOLUME = "2g"
# Times with the full NTFS precision: ninja compares file times, and a zip's own are only exact to two seconds.
LEVEL = "-mx=1"
TIMES = ["-mtc=on"]


def seven_zip() -> str:
    found = shutil.which("7z") or shutil.which("7z.exe")
    default = Path(r"C:\Program Files\7-Zip\7z.exe")
    if found:
        return found
    if default.exists():
        return str(default)
    raise SystemExit("7-Zip is needed (7z.exe)")


def volumes(folder: Path) -> list[Path]:
    """The volumes of the state archive in `folder`, in order (`state.zip.001`, `.002`, ...)."""
    return sorted(folder.glob(f"{ARCHIVE}.[0-9][0-9][0-9]"))


def pack(root: str | None, out: Path) -> list[Path]:
    """Writes the volumes of `<root>/<version>` into `out` (replacing earlier ones)."""
    layout = layout_for(root)
    folder = layout.src.parent
    if not folder.exists():
        raise SystemExit(f"nothing to pack: {folder} does not exist")
    out.mkdir(parents=True, exist_ok=True)
    for old in volumes(out):
        old.unlink()
    log(f"packing {folder} into {out}")
    subprocess.run([seven_zip(), "a", "-tzip", LEVEL, *TIMES, "-mmt=on", f"-v{VOLUME}", "-bso0", "-bsp0",
                    str(out / ARCHIVE), str(folder)], check=True)
    parts = volumes(out)
    log(f"{len(parts)} volumes, {sum(p.stat().st_size for p in parts) / 2**30:.1f} GiB")
    return parts


def unpack(root: str | None, source: Path) -> None:
    """Restores the state packed by `pack` under the same root (paths inside the build output are absolute)."""
    layout = layout_for(root)
    parts = volumes(source)
    if not parts:
        raise SystemExit(f"no {ARCHIVE} volumes in {source}")
    log(f"unpacking {len(parts)} volumes into {layout.root}")
    # The archive holds the folder as `<version>/...`; 7z needs the first volume and finds the rest.
    subprocess.run([seven_zip(), "x", "-y", "-bso0", "-bsp0", f"-o{layout.root}", str(parts[0])], check=True)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("pack", "unpack"):
        step = commands.add_parser(name)
        step.add_argument("--root")
    commands.choices["pack"].add_argument("--out", type=Path, required=True)
    commands.choices["unpack"].add_argument("--from", dest="source", type=Path, required=True)
    args = parser.parse_args(argv)
    if args.command == "pack":
        pack(args.root, args.out)
    else:
        unpack(args.root, args.source)
    return 0


if __name__ == "__main__":
    sys.exit(main())
