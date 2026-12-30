"""Applies the Luzarix patch series and the `src/luzarix` component to a prepared Chromium tree, so that ninja rebuilds
only what really changed.

The series is applied to a temporary copy of the files it touches, taken from pristine copies (the files as they
were before Luzarix touched them, kept in `<state>/pristine/`). A file of the tree is written only when its content
differs from the result, so every other file keeps its modification time. Files a previous series touched and the
current one does not are restored. `apply-state.json` remembers what was touched. A conflicting patch fails with its
name before anything in the tree changes. Then the files of `site-names.list` get the real names of sites back
(`site_names.py`), and the icons of the brand take the place of Chromium's (`brand_icons.py`).
"""

from __future__ import annotations

import hashlib
import shutil
import subprocess
import tempfile
from pathlib import Path

from common import read_json, write_json
from site_names import SiteNames

OWN_PREFIX = "luzarix/"
STATE_FILE = "apply-state.json"


class PatchConflict(Exception):
    """A patch of the series does not apply."""


def series_patches(patches_dir: Path) -> list[Path]:
    series = patches_dir / "series"
    lines = series.read_text(encoding="utf-8").splitlines() if series.exists() else []
    return [patches_dir / line.strip() for line in lines if line.strip() and not line.strip().startswith("#")]


def touched_files(patches: list[Path]) -> set[str]:
    """Upstream files the patches touch (files under `luzarix/` come from the component instead)."""
    touched = set()
    for patch in patches:
        for line in patch.read_text(encoding="utf-8").splitlines():
            if line.startswith(("--- ", "+++ ")):
                path = line[4:].split("\t")[0].strip()
                path = path[2:] if path.startswith(("a/", "b/")) else path
                if path != "/dev/null" and not path.startswith(OWN_PREFIX):
                    touched.add(path)
    return touched


def pristine(tree: Path, pristine_dir: Path, rel: str) -> bytes | None:
    """The file before Luzarix touched it (saved on first use); `None` when the series creates it."""
    saved = pristine_dir / rel
    absent = pristine_dir / (rel + ".absent")
    if saved.exists():
        return saved.read_bytes()
    if absent.exists():
        return None
    current = tree / rel
    saved.parent.mkdir(parents=True, exist_ok=True)
    if current.exists():
        shutil.copy2(current, saved)
        return saved.read_bytes()
    absent.write_bytes(b"")
    return None


def render(tree: Path, pristine_dir: Path, patches: list[Path], touched: set[str], patch_bin: str) -> dict:
    """Content of every file the patches touch after the series, computed in a temporary folder."""
    with tempfile.TemporaryDirectory(prefix="luzarix-apply-") as temporary:
        work = Path(temporary)
        for rel in touched:
            content = pristine(tree, pristine_dir, rel)
            if content is not None:
                (work / rel).parent.mkdir(parents=True, exist_ok=True)
                (work / rel).write_bytes(content)
        for patch in patches:
            result = subprocess.run([patch_bin, "-p1", "--forward", "--no-backup-if-mismatch", "--batch", "-d",
                                     str(work), "-i", str(patch)], capture_output=True, text=True)
            if result.returncode != 0:
                raise PatchConflict(f"{patch.name} does not apply:\n{result.stdout}{result.stderr}")
        return {rel: (work / rel).read_bytes() if (work / rel).exists() else None for rel in touched}


def write_if_changed(path: Path, content: bytes | None) -> bool:
    """Writes (or deletes, for `None`) only when the content differs; returns whether the file changed."""
    if content is None:
        if path.exists():
            path.unlink()
            return True
        return False
    if path.exists() and path.read_bytes() == content:
        return False
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(content)
    return True


def sync_component(component: Path, target: Path) -> list[str]:
    """Copies `src/luzarix` into the tree: changed files only; files no longer in the component are removed."""
    changed = []
    wanted = {p.relative_to(component).as_posix() for p in component.rglob("*") if p.is_file()}
    for rel in sorted(wanted):
        if write_if_changed(target / rel, (component / rel).read_bytes()):
            changed.append(OWN_PREFIX + rel)
    if target.exists():
        for path in sorted(target.rglob("*"), reverse=True):
            rel = path.relative_to(target).as_posix()
            if path.is_file() and rel not in wanted:
                path.unlink()
                changed.append(OWN_PREFIX + rel)
    return changed


def series_digest(patches: list[Path]) -> str:
    digest = hashlib.sha256()
    for patch in patches:
        digest.update(patch.name.encode() + b"\0" + patch.read_bytes())
    return digest.hexdigest()


def restore_names(rendered: dict, names: SiteNames, tree: Path, pristine_dir: Path) -> None:
    """Puts the real names into the listed files, patched or not."""
    for rel in names.files:
        content = rendered[rel] if rel in rendered else pristine(tree, pristine_dir, rel)
        if content is None:
            raise SystemExit(f"site-names.list: {rel} is not in the tree")
        rendered[rel] = names.restored(rel, content)


def put_icons(rendered: dict, icons: dict[str, bytes], tree: Path, pristine_dir: Path) -> None:
    """Puts whole files in the place of Chromium's; the originals are kept as those of patched files are."""
    for rel, content in icons.items():
        if not (tree / rel).is_file():
            raise SystemExit(f"brand_icons.py: this Chromium has no {rel}; where is that icon now?")
        pristine(tree, pristine_dir, rel)
        rendered[rel] = content


def apply_series(tree: Path, patches_dir: Path, component: Path, state_dir: Path, patch_bin: str,
                 names: SiteNames | None = None, icons: dict[str, bytes] | None = None) -> list[str]:
    """Brings the tree to the current series, names, icons and component; returns the files that changed."""
    state = read_json(state_dir / STATE_FILE, {"touched": []})
    patches = series_patches(patches_dir)
    pristine_dir = state_dir / "pristine"
    rendered = render(tree, pristine_dir, patches, touched_files(patches), patch_bin)
    if names is not None:
        restore_names(rendered, names, tree, pristine_dir)
    put_icons(rendered, icons or {}, tree, pristine_dir)
    current = set(rendered)
    changed = []
    for rel in sorted(set(state["touched"]) - current):
        if write_if_changed(tree / rel, pristine(tree, pristine_dir, rel)):
            changed.append(rel)
    for rel, content in sorted(rendered.items()):
        if write_if_changed(tree / rel, content):
            changed.append(rel)
    changed += sync_component(component, tree / "luzarix")
    write_json(state_dir / STATE_FILE, {"touched": sorted(current), "series": series_digest(patches)})
    return changed
