"""Patches written as anchored edits (WU-A-09, engine/patches/README.md): a spec names, per upstream file, exact anchors
and what replaces them; the tool applies them to the file's state before Luzarix touched it (the series' pristine copy,
else the tree's own file) and writes the unified diff in the series' format. An anchor must be unique in its file, so
a move to another Chromium version either regenerates the patch exactly or says which anchor moved.

A spec is a Python file next to the patches (`engine/patches/specs/<name>.py`) with
    PATCH = "luzarix/20-fingerprint/identity/storage-quota.patch"      # relative to engine/patches
    EDITS = {"path/in/chromium.cc": [(anchor, replacement), ...], ...}
and may use `include_after(own_header, ours)`.

Usage: python engine/build/anchored.py <spec.py> [--root <work root>] [--check]
`--check` only reports whether the patch on disk equals what the spec makes.
"""

from __future__ import annotations

import argparse
import importlib.util
import sys
from pathlib import Path

import common
from rebase_refresh import file_diff

PATCHES = common.ENGINE / "patches"


def include_after(own_header: str, ours: str) -> tuple[str, str]:
    """The edit that adds `#include "<ours>"` right after a file's own header (a separate include block)."""
    line = f'#include "{own_header}"\n'
    return line, line + f'\n#include "{ours}"  // Luzarix\n'


def before_state(layout: common.Layout, rel: str) -> str:
    """The file as Luzarix finds it: the series' pristine copy when the file is already patched, else the tree's."""
    pristine = layout.state / "pristine" / rel
    source = pristine if pristine.exists() else layout.src / rel
    return source.read_bytes().decode("utf-8")


def edited(rel: str, before: str, edits: list[tuple[str, str]]) -> str:
    after = before
    for anchor, replacement in edits:
        count = after.count(anchor)
        if count != 1:
            raise SystemExit(f"{rel}: the anchor is found {count} times (it must be unique): {anchor[:70]!r}")
        after = after.replace(anchor, replacement)
    return after


def make_patch(layout: common.Layout, edits: dict[str, list[tuple[str, str]]]) -> str:
    text = ""
    for rel, changes in edits.items():
        before = before_state(layout, rel)
        text += file_diff(rel, before.encode("utf-8"), edited(rel, before, changes).encode("utf-8"))
    return text


def load_spec(path: Path):
    spec = importlib.util.spec_from_file_location(path.stem, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[path.stem] = module
    spec.loader.exec_module(module)
    return module


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("spec", type=Path)
    parser.add_argument("--root", help="engine work root")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args(argv)
    spec = load_spec(args.spec.resolve())
    text = make_patch(common.layout_for(args.root), spec.EDITS).encode("utf-8")
    target = PATCHES / spec.PATCH
    if args.check:
        same = target.exists() and target.read_bytes() == text
        print(f"{spec.PATCH}: {'as the spec makes it' if same else 'differs from the spec'}")
        return 0 if same else 1
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(text)
    print(f"{spec.PATCH}: written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
