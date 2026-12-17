"""Shared paths, pinned versions and helpers of the engine build scripts.

The engine is built in a work root outside the repository (an NTFS disk with ~150 GB free). The root comes from
`--root`, the environment variable `LB_ENGINE_ROOT`, or `engine/build/local.json` (`{"root": "..."}`, not committed).

    <root>/downloads/                      source tarball and toolchain downloads
    <root>/tools/ungoogled-chromium/       pinned ungoogled-chromium (UNGOOGLED_COMMIT)
    <root>/tools/ungoogled-chromium-windows/
    <root>/<chromium version>/src/         the Chromium tree
    <root>/<chromium version>/state/       markers, apply-state.json, pristine copies, logs
"""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import stat
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
ENGINE = REPO / "engine"
LOCAL_CONFIG = Path(__file__).resolve().parent / "local.json"
UNGOOGLED_URL = "https://github.com/ungoogled-software/ungoogled-chromium.git"
UNGOOGLED_WINDOWS_URL = "https://github.com/ungoogled-software/ungoogled-chromium-windows.git"


@dataclass(frozen=True)
class Pins:
    """Versions pinned in the repository."""

    chromium: str
    ungoogled: str
    ungoogled_windows: str

    @staticmethod
    def read(engine: Path = ENGINE) -> "Pins":
        def pin(name: str) -> str:
            return (engine / name).read_text(encoding="utf-8").strip()

        return Pins(pin("CHROMIUM_VERSION"), pin("UNGOOGLED_COMMIT"), pin("UNGOOGLED_WINDOWS_COMMIT"))


@dataclass(frozen=True)
class Layout:
    """Folders of one engine work root and Chromium version."""

    root: Path
    version: str

    @property
    def downloads(self) -> Path:
        return self.root / "downloads"

    @property
    def tools(self) -> Path:
        return self.root / "tools"

    @property
    def ungoogled(self) -> Path:
        return self.tools / "ungoogled-chromium"

    @property
    def ungoogled_windows(self) -> Path:
        return self.tools / "ungoogled-chromium-windows"

    @property
    def src(self) -> Path:
        return self.root / self.version / "src"

    @property
    def state(self) -> Path:
        return self.root / self.version / "state"

    def out(self, config: str) -> Path:
        return self.src / "out" / config


def work_root(explicit: str | None = None) -> Path:
    """The engine work root from the argument, the environment or `local.json`."""
    if explicit:
        return Path(explicit)
    if os.environ.get("LB_ENGINE_ROOT"):
        return Path(os.environ["LB_ENGINE_ROOT"])
    if LOCAL_CONFIG.exists():
        return Path(json.loads(LOCAL_CONFIG.read_text(encoding="utf-8"))["root"])
    raise SystemExit("set the engine work root: --root, LB_ENGINE_ROOT or engine/build/local.json")


def dev_exe() -> Path:
    """The dev build of the work root's engine: what the checks run when no `--exe` is given. Looked up only then: a
    CI release job has an unpacked engine and no work root (2026-12-17, every check stopped before it began)."""
    return work_root(None) / Pins.read().chromium / "src/out/dev/chrome.exe"


def layout_for(root_arg: str | None) -> Layout:
    return Layout(work_root(root_arg), Pins.read().chromium)


def log(message: str) -> None:
    print(f"[engine] {message}", flush=True)


def sha256_file(path: Path, chunk: int = 1 << 20) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while block := stream.read(chunk):
            digest.update(block)
    return digest.hexdigest()


def read_json(path: Path, default=None):
    if not path.exists():
        return default
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, value) -> None:
    """Writes JSON atomically (temporary file + rename)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    os.replace(temporary, path)


def run(cmd: list[str], cwd: Path | None = None, env: dict | None = None) -> None:
    log(" ".join(str(part) for part in cmd))
    subprocess.run([str(part) for part in cmd], cwd=cwd, env=env, check=True)


def find_patch(tree_patch: Path | None = None) -> str | None:
    """GNU patch for applying the series. The one in the Chromium tree (`third_party/git`) when the tree has it, else
    the one of Git for Windows, else any on PATH — last, because a Windows machine may carry an old build of it (Strawberry
    Perl's 2.5.9 stops with an assertion on a hunk it cannot place)."""
    if tree_patch is not None and tree_patch.exists():
        return str(tree_patch)
    git = shutil.which("git")
    if git:
        beside = Path(git).resolve().parents[1] / "usr" / "bin" / "patch.exe"
        for candidate in (beside, Path(git).resolve().parents[2] / "usr" / "bin" / "patch.exe"):
            if candidate.exists():
                return str(candidate)
    return shutil.which("patch")


def remove_tree(path: Path) -> None:
    """Removes a folder, read-only files included (git keeps its packs read-only on Windows)."""

    def writable_again(function, name, _error):
        os.chmod(name, stat.S_IWRITE)
        function(name)

    if path.exists():
        shutil.rmtree(path, onexc=writable_again)


def ungoogled_utils(layout: Layout) -> Path:
    """Puts the pinned ungoogled-chromium `utils/` on the import path and returns it."""
    utils = layout.ungoogled / "utils"
    if not utils.exists():
        raise SystemExit(f"ungoogled-chromium is not fetched: {utils} (run fetch.py)")
    if str(utils) not in sys.path:
        sys.path.insert(0, str(utils))
    return utils
