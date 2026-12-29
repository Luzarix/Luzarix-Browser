"""Which icons a build gets, decided here for the manager (`ci/program_build.py`) and the engine
(`engine/build/apply.py`) alike: those of Luzarix while the folder `brand/` is there (`TRADEMARKS.md`), the neutral ones
of the sources in a copy of the repository without it. A folder that is not whole stops the build, so a program never
has half of them.
"""

from __future__ import annotations

from collections.abc import Iterable
from pathlib import Path

BRAND = Path(__file__).resolve().parents[1] / "brand"


def files(folder: Path) -> set[str]:
    """The files of a folder that hold something."""
    return {path.relative_to(folder).as_posix() for path in folder.rglob("*") if path.is_file() and path.stat().st_size}


def icons(part: str, needed: Iterable[str], brand: Path = BRAND) -> Path | None:
    """The folder of the icons of `part` (`manager` or `engine`) with exactly the files `needed`; none without `brand/`."""
    if not brand.exists():
        return None
    folder, needed = brand / part, set(needed)
    found = files(folder)
    problems = [f"{name} is missing or empty" for name in sorted(needed - found)]
    problems += [f"{name} is not used" for name in sorted(found - needed)]
    if problems:
        raise SystemExit(f"the icons in brand/{part} are not whole (brand/README.md): " + "; ".join(problems))
    return folder
