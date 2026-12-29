"""Prepares the Chromium tree: the base once per version (`--stage base`: ungoogled-chromium and its Windows layer),
then the Luzarix series and component on every change (`--stage luzarix`, the default `all` runs both).

Only files whose content changes are written, so ninja rebuilds only what a change really touched.

Usage: python engine/build/apply.py [--root <work root>] [--stage base|luzarix|all]
"""

from __future__ import annotations

import argparse

from apply_base import PATCH_RELATIVE, apply_base
from apply_series import PatchConflict, apply_series
from brand_icons import brand_icons, renew_programs
from common import ENGINE, find_patch, layout_for, log
from site_names import site_names


def patch_binary(src_patch) -> str:
    """GNU patch: the one ungoogled-chromium-windows unpacks into the tree, or the one of Git for Windows."""
    found = find_patch(src_patch)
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
        icons = brand_icons()
        try:
            changed = apply_series(layout.src, ENGINE / "patches", ENGINE / "src" / "luzarix", layout.state,
                                   patch_binary(layout.src / PATCH_RELATIVE), site_names(layout), icons)
        except PatchConflict as conflict:
            log(f"error: {conflict}")
            return 1
        log(f"luzarix stage: {len(changed)} files changed; the icons are {'of brand/' if icons else 'those of Chromium'}")
        for path in changed[:50]:
            log(f"  {path}")
        if renew_programs(layout.src, layout.state, icons):
            log("the programs get another icon: their resources are compiled again")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
