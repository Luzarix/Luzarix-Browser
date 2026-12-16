"""The compile gate of a CI build: the object files of everything the Luzarix series touches or adds (the files of
the patches and of `engine/src/luzarix`), found through ninja's compilation database. Built first, they show a
compile error of our own code in an hour instead of after a day of compiling Chromium; their dependencies (generated
headers, mojom, protos) are built on the way, nothing else.

Usage: python engine/build/touched.py --root <work root> --config official [--out <file>]   (prints one target a line)
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path
from typing import Iterable

from apply_series import OWN_PREFIX, series_patches, touched_files
from common import ENGINE, layout_for
from vs_env import build_env

SOURCE_SUFFIXES = (".cc", ".cpp", ".c", ".mm")
FILE_LINE = re.compile(r'^\s*"file":\s*"(?P<path>[^"]+)"')
OUTPUT_LINE = re.compile(r'^\s*"output":\s*"(?P<path>[^"]+)"')


def wanted_sources(patches_dir: Path, component: Path) -> set[str]:
    """Sources (relative to `src`) the series changes plus the component's own, compiled as `luzarix/...`."""
    own = {OWN_PREFIX + p.relative_to(component).as_posix() for p in component.rglob("*") if p.is_file()}
    upstream = touched_files(series_patches(patches_dir))
    # Unit tests of the component are not part of the `chrome` target.
    return {path for path in upstream | own
            if path.endswith(SOURCE_SUFFIXES) and not path.startswith(OWN_PREFIX + "test/")}


def objects_of(lines: Iterable[str], sources: set[str]) -> dict[str, str]:
    """From the lines of `ninja -t compdb`: the object file of each wanted source, by path relative to `src`. The
    database lists `"file"` before `"output"` in every entry."""
    found: dict[str, str] = {}
    current: str | None = None
    for line in lines:
        match = FILE_LINE.match(line)
        if match:
            relative = re.sub(r"^(\.\./)+", "", match["path"].replace("\\\\", "/"))
            current = relative if relative in sources else None
            continue
        match = OUTPUT_LINE.match(line)
        if match and current is not None:
            found[current] = match["path"].replace("\\\\", "/")
            current = None
    return found


def gate_targets(root: str | None, config: str) -> tuple[list[str], list[str]]:
    """The object targets to build first, and the wanted sources the database has no object for."""
    layout = layout_for(root)
    sources = wanted_sources(ENGINE / "patches", ENGINE / "src" / "luzarix")
    ninja = layout.src / "third_party" / "ninja" / "ninja.exe"
    process = subprocess.Popen([str(ninja), "-C", str(layout.out(config)), "-t", "compdb", "cxx", "cc", "objcxx"],
                               cwd=layout.src, env=build_env(), stdout=subprocess.PIPE, text=True,
                               encoding="utf-8", errors="replace")
    objects = objects_of(process.stdout, sources)
    process.wait()
    return sorted(objects.values()), sorted(sources - objects.keys())


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root")
    parser.add_argument("--config", default="official")
    parser.add_argument("--out", type=Path)
    args = parser.parse_args(argv)
    targets, missing = gate_targets(args.root, args.config)
    text = "\n".join(targets) + "\n"
    if args.out:
        args.out.write_text(text, encoding="utf-8")
    else:
        sys.stdout.write(text)
    if missing:
        print(f"[engine] no object for {len(missing)} sources (not built on this platform): {missing[:5]}",
              file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
