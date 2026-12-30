"""The licences of the foreign code in the programs, as one text file for the installer and the archives: every crate of
the service and of the manager and every package of the manager's page, with the licence files their authors put beside
the code. A part without such a file is listed with its licence and its authors; the texts of the common licences are in
the others.

Usage: python ci/third_party.py <file>
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path

from program_version import REPO

PROGRAMS = {"service/Cargo.toml": ("lbd", "lbctl", "lb-mcp"),
            "apps/manager/src-tauri/Cargo.toml": ("luzarix-browser-manager",)}
TRIPLE = "x86_64-pc-windows-msvc"
PAGE = REPO / "apps" / "manager"
NAMES = ("licence", "license", "copying", "copyright", "notice", "unlicense")
LINE = "=" * 100
HEAD = """\
Third-party software in Luzarix Browser

The programs contain the software listed here under the licences below. What the project itself has taken over is named
in NOTICE. The browser engine has a list of its own: open chrome://credits in a profile.
"""


@dataclass(frozen=True, order=True)
class Part:
    """A crate or a package."""

    name: str
    version: str
    licence: str
    source: str
    authors: str
    folder: Path

    def files(self) -> list[Path]:
        """What its authors say about its licence."""
        return sorted(f for f in self.folder.iterdir() if f.is_file() and f.name.lower().startswith(NAMES))


def names(authors: list[str]) -> str:
    return ", ".join(re.sub(r"\s*<[^>]*>", "", author) for author in authors)


def crates_of(metadata: dict, programs: tuple[str, ...]) -> set[Part]:
    """The foreign crates that are built into these programs of a workspace; what only builds or tests them is not."""
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node["deps"] for node in metadata["resolve"]["nodes"]}
    waiting = [crate for crate in metadata["workspace_members"] if packages[crate]["name"] in programs]
    seen: set[str] = set()
    while waiting:
        crate = waiting.pop()
        if crate not in seen:
            seen.add(crate)
            waiting += [d["pkg"] for d in nodes[crate] if any(kind["kind"] is None for kind in d["dep_kinds"])]
    foreign = (packages[crate] for crate in seen if packages[crate]["source"])
    return {Part(p["name"], p["version"], p["license"] or "", p["repository"] or "", names(p["authors"]),
                 Path(p["manifest_path"]).parent) for p in foreign}


def crates(manifest: Path, programs: tuple[str, ...]) -> set[Part]:
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", TRIPLE]
    done = subprocess.run(command, capture_output=True, encoding="utf-8", check=True, cwd=manifest.parent)
    return crates_of(json.loads(done.stdout), programs)


def packages(page: Path) -> set[Part]:
    """The packages of the page, from its lock file; those for development are not in it."""
    locked = json.loads((page / "package-lock.json").read_text(encoding="utf-8"))["packages"]
    found = set()
    for place, package in locked.items():
        if place and not package.get("dev") and (page / place).is_dir():
            name = place.rpartition("node_modules/")[2]
            found.add(Part(name, package["version"], package.get("license", ""), f"https://www.npmjs.com/package/{name}",
                           "", page / place))
    return found


def text_of(parts: set[Part]) -> str:
    """Equal texts are written once, with everything they belong to."""
    texts, silent = defaultdict(set), []
    for part in sorted(parts):
        files = part.files()
        if not files:
            silent.append(part)
        for file in files:
            texts["\n".join(file.read_text(encoding="utf-8", errors="replace").split("\n")).strip()].add(part)
    blocks = [HEAD]
    if silent:
        lines = [f"- {p.name} {p.version}: {p.licence}; {p.authors or 'authors not named'}; {p.source}" for p in silent]
        blocks.append("\n".join(["Without a licence file of their own:", "", *lines]))
    for text, owners in sorted(texts.items(), key=lambda entry: min(entry[1])):
        owned = "\n".join(f"- {p.name} {p.version} ({p.licence}) {p.source}" for p in sorted(owners))
        blocks.append(f"{owned}\n\n{text}")
    return f"\n\n{LINE}\n\n".join(blocks) + "\n"


def write(path: Path) -> Path:
    parts = packages(PAGE).union(*(crates(REPO / manifest, programs) for manifest, programs in PROGRAMS.items()))
    path.write_text(text_of(parts), encoding="utf-8")
    print(f"{path.name}: {len(parts)} parts, {path.stat().st_size / 1e3:.0f} KB")
    return path


if __name__ == "__main__":
    write(Path(sys.argv[1]))
