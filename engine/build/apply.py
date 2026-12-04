"""Prepares the Chromium tree: the base once per version (`--stage base`: ungoogled-chromium and its Windows layer),
then the Luzarix series and component on every change (`--stage luzarix`, the default `all` runs both).

Only files whose content changes are written, so ninja rebuilds only what a change really touched.

Usage: python engine/build/apply.py [--root <work root>] [--stage base|luzarix|all]
"""

from __future__ import annotations

import argparse
import shutil

from apply_base import PATCH_RELATIVE, apply_base
from apply_series import PatchConflict, apply_series
from common import ENGINE, layout_for, log


def patch_binary(src_patch) -> str:
    """GNU patch: the one ungoogled-chromium-windows unpacks into the tree, or one on PATH."""
    if src_patch.exists():
        return str(src_patch)
    found = shutil.which("patch")
    if not found:
        raise SystemExit("GNU patch not found (run the base stage first, or install Git for Windows)")
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", help="engine work root")
    parser.add_argument("--stage", choices=["base", "luzarix", "all"], default="all")
    args = parser.parse_args(argv)
    layout = layout_for(args.root)
    if not layout.src.exists():
        raise SystemExit(f"no Chromium tree at {layout.src}: run fetch.py first")
    if args.stage in ("base", "all"):
        apply_base(layout)
    if args.stage in ("luzarix", "all"):
        try:
            changed = apply_series(layout.src, ENGINE / "patches", ENGINE / "src" / "luzarix", layout.state,
                                   patch_binary(layout.src / PATCH_RELATIVE))
        except PatchConflict as conflict:
            log(f"error: {conflict}")
            return 1
        log(f"luzarix stage: {len(changed)} files changed")
        for path in changed[:50]:
            log(f"  {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
