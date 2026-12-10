"""Refresh of the series after a move to another Chromium version (WU-A-09): every patch is applied in order to the
new version's base (`rebase.py sparse` keeps it in `<out>/base`) and written again as an exact diff against it, so
the series carries no offsets or fuzz into the next move. A resolved conflict is given as a replacement patch at the
same relative path under `<out>/patches/`.
"""

from __future__ import annotations

import difflib
import shutil
import subprocess
from pathlib import Path

from rebase_sparse import file_sections

NO_NEWLINE = "\\ No newline at end of file\n"


def file_diff(rel: str, before: bytes | None, after: bytes) -> str:
    """One file's section in the series' format: `diff --git`, three lines of context, `/dev/null` for a new file."""
    old = before.decode("utf-8").splitlines(keepends=True) if before is not None else []
    new = after.decode("utf-8").splitlines(keepends=True)
    if old == new:
        return ""
    head = f"diff --git a/{rel} b/{rel}\n" + ("new file mode 100644\n" if before is None else "")
    lines = difflib.unified_diff(old, new, "/dev/null" if before is None else f"a/{rel}", f"b/{rel}", n=3)
    return head + "".join(line if line.endswith("\n") else line + "\n" + NO_NEWLINE for line in lines)


def apply_patch(patch_bin: str, tree: Path, patch: Path) -> None:
    outcome = subprocess.run([patch_bin, "-p1", "--forward", "--batch", "--no-backup-if-mismatch", "--reject-file=-",
                              "-d", str(tree), "-i", str(patch)], capture_output=True, text=True)
    if outcome.returncode:
        raise SystemExit(f"{patch}: does not apply\n{(outcome.stdout + outcome.stderr)[-2000:]}")


def refreshed(base: Path, patches: list[Path], patches_root: Path, resolved: Path, work: Path,
              patch_bin: str) -> dict[Path, str]:
    """The new text of every patch, exact against `base`; a patch that does not apply stops the refresh."""
    shutil.rmtree(work, ignore_errors=True)
    shutil.copytree(base, work)
    texts = {}
    for patch in patches:
        replacement = resolved / patch.relative_to(patches_root)
        source = replacement if replacement.exists() else patch
        files = list(file_sections(source.read_text(encoding="utf-8")))
        before = {rel: (work / rel).read_bytes() if (work / rel).exists() else None for rel in files}
        apply_patch(patch_bin, work, source)
        texts[patch] = "".join(file_diff(rel, before[rel], (work / rel).read_bytes()) for rel in files)
    return texts


def write_series(texts: dict[Path, str]) -> list[str]:
    """Writes the refreshed patches (LF endings); returns the names of those that changed."""
    changed = []
    for patch, text in texts.items():
        data = text.encode("utf-8")
        if patch.read_bytes() != data:
            patch.write_bytes(data)
            changed.append(patch.name)
    return changed
