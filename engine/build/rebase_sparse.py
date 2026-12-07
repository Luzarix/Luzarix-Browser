"""A sparse source tree of another Chromium version for a rebase rehearsal (WU-A-09): only the files the Luzarix series
touches, taken from that version's source tarball and brought to the state the base stage gives them — the hunks of
the ungoogled-chromium patches for these files, then domain substitution. Needs a few hundred MB instead of a full
tree (~150 GB with a build).
"""

from __future__ import annotations

import re
import subprocess
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

from common import Layout, log, ungoogled_utils
from fetch import seven_zip


@dataclass
class LayerResult:
    """How the ungoogled-chromium layer went on the sparse tree."""

    applied: list[str] = field(default_factory=list)
    failed: dict[str, str] = field(default_factory=dict)
    missing: list[str] = field(default_factory=list)


def extract_files(tarball: Path, version: str, files: list[str], target: Path) -> list[str]:
    """Extracts `files` (paths relative to src) of `tarball` into `target`; returns those the tarball lacks."""
    target.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="luzarix-rebase-") as temporary:
        listing = Path(temporary) / "files.txt"
        listing.write_text("".join(f"chromium-{version}/{rel}\n" for rel in files), encoding="utf-8")
        log(f"extracting {len(files)} files of {tarball.name} (reads the whole archive)")
        unpack = subprocess.Popen([seven_zip(), "x", "-so", str(tarball)], stdout=subprocess.PIPE)
        subprocess.run([seven_zip(), "x", "-si", "-ttar", "-aoa", "-bd", f"-i@{listing}", f"-o{temporary}"],
                       stdin=unpack.stdout, stdout=subprocess.DEVNULL, check=False)
        unpack.wait()
        root = Path(temporary) / f"chromium-{version}"
        missing = []
        for rel in files:
            source = root / rel
            if not source.exists():
                missing.append(rel)
                continue
            (target / rel).parent.mkdir(parents=True, exist_ok=True)
            (target / rel).write_bytes(source.read_bytes())
    return missing


def file_sections(diff: str) -> dict[str, str]:
    """The sections of a unified diff by the file they change (`+++ b/<path>`)."""
    lines = diff.splitlines(keepends=True)
    starts = [i for i in range(len(lines) - 1) if lines[i].startswith("--- ") and lines[i + 1].startswith("+++ ")]
    sections = {}
    for index, start in enumerate(starts):
        end = starts[index + 1] if index + 1 < len(starts) else len(lines)
        path = re.sub(r"^\+\+\+ (b/)?", "", lines[start + 1]).split("\t")[0].strip()
        sections[path] = sections.get(path, "") + "".join(lines[start:end])
    return sections


def apply_ungoogled_layer(layout: Layout, tree: Path, files: set[str], patch_bin: str) -> LayerResult:
    """Applies, in series order, the hunks of the pinned ungoogled-chromium (and its Windows layer) patches that
    touch `files`; a hunk that does not apply on the new version is recorded, not fatal."""
    result = LayerResult()
    for patches_dir in (layout.ungoogled / "patches", layout.ungoogled_windows / "patches"):
        series = [line.strip() for line in (patches_dir / "series").read_text(encoding="utf-8").splitlines()
                  if line.strip() and not line.startswith("#")]
        for name in series:
            sections = file_sections((patches_dir / name).read_text(encoding="utf-8", errors="replace"))
            wanted = "".join(text for path, text in sections.items() if path in files)
            if not wanted:
                continue
            outcome = subprocess.run([patch_bin, "-p1", "--forward", "--batch", "--no-backup-if-mismatch",
                                      "--reject-file=-", "-d", str(tree)], input=wanted, capture_output=True,
                                     text=True)
            label = f"{patches_dir.parent.name}/{name}"
            if outcome.returncode == 0:
                result.applied.append(label)
            else:
                result.failed[label] = (outcome.stdout + outcome.stderr)[-1500:]
    return result


def substitute_domains(layout: Layout, tree: Path) -> None:
    """ungoogled-chromium's domain substitution on the files present in `tree`."""
    ungoogled_utils(layout)
    import domain_substitution  # noqa: PLC0415

    domain_substitution.apply_substitution(layout.ungoogled / "domain_regex.list",
                                           layout.ungoogled / "domain_substitution.list", tree, None)
