"""The base of a Chromium tree, done once per Chromium version: ungoogled-chromium's pruning, the Windows toolchain
downloads, the ungoogled-chromium and ungoogled-chromium-windows patch series, domain substitution and the Rust
toolchain folder — the steps of ungoogled-chromium-windows, with its own `utils/` as a pinned dependency.

Each step records itself in `<state>/base.json` and is skipped when done.
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

from common import Layout, log, read_json, ungoogled_utils, write_json

BASE_STATE = "base.json"
PATCH_RELATIVE = Path("third_party/git/usr/bin/patch.exe")


def step_prune(layout: Layout) -> None:
    import prune_binaries  # noqa: PLC0415 (ungoogled-chromium utils)

    listed = (layout.ungoogled / "pruning.list").read_text(encoding="utf-8").splitlines()
    missing = prune_binaries.prune_files(layout.src, listed)
    if missing:
        log(f"warning: {len(missing)} files of the pruning list were already absent")


def step_downloads(layout: Layout) -> None:
    import downloads  # noqa: PLC0415
    from _common import ExtractorEnum  # noqa: PLC0415

    info = downloads.DownloadInfo([layout.ungoogled_windows / "downloads.ini"])
    layout.downloads.mkdir(parents=True, exist_ok=True)
    downloads.retrieve_downloads(info, layout.downloads, None, True, False)
    downloads.check_downloads(info, layout.downloads, None)
    for folder in ("third_party/microsoft_dxheaders/src", "third_party/devtools-frontend/src/third_party/esbuild"):
        target = layout.src / folder
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True)
    seven_zip = shutil.which("7z") or r"C:\Program Files\7-Zip\7z.exe"
    extractors = {ExtractorEnum.SEVENZIP: seven_zip, ExtractorEnum.WINRAR: None}
    downloads.unpack_downloads(info, layout.downloads, None, layout.src, extractors)


def step_patches(layout: Layout) -> None:
    import patches  # noqa: PLC0415

    patch_bin = layout.src / PATCH_RELATIVE
    for patches_dir in (layout.ungoogled / "patches", layout.ungoogled_windows / "patches"):
        series = list(patches.generate_patches_from_series(patches_dir, resolve=True))
        log(f"applying {len(series)} patches of {patches_dir.parent.name}")
        patches.apply_patches(series, layout.src, patch_bin_path=patch_bin)


def step_domains(layout: Layout) -> None:
    import domain_substitution  # noqa: PLC0415

    cache = layout.state / "domsubcache.tar.gz"
    if cache.exists():
        cache.unlink()
    domain_substitution.apply_substitution(layout.ungoogled / "domain_regex.list",
                                           layout.ungoogled / "domain_substitution.list", layout.src, cache)


def step_rust(layout: Layout) -> None:
    """Puts the downloaded Rust toolchains where Chromium expects them (as ungoogled-chromium-windows does)."""
    third_party = layout.src / "third_party"
    target = third_party / "rust-toolchain"
    host = third_party / "rust-toolchain-x64"
    for source in (host, third_party / "rust-toolchain-x86", third_party / "rust-toolchain-arm"):
        for kind in ("bin", "lib"):
            if kind == "bin" and source != host:
                continue
            (target / kind).mkdir(parents=True, exist_ok=True)
            for item in source.glob(f"*/{kind}/*"):
                copy = shutil.copytree if item.is_dir() else shutil.copy2
                kwargs = {"dirs_exist_ok": True} if item.is_dir() else {}
                copy(item, target / kind / item.name, **kwargs)
    for item in (third_party / "rust-toolchain-x64-dev").glob("*/lib/*"):
        shutil.copytree(item, target / "lib" / item.name, dirs_exist_ok=True)
    rustc = host / "rustc" / "bin" / "rustc.exe"
    version = subprocess.run([str(rustc), "--version"], capture_output=True, text=True, check=True).stdout
    (target / "INSTALLED_VERSION").write_text(version, encoding="utf-8")


STEPS = [("prune", step_prune), ("downloads", step_downloads), ("patches", step_patches),
         ("domains", step_domains), ("rust", step_rust)]


def apply_base(layout: Layout) -> None:
    ungoogled_utils(layout)
    state_path = layout.state / BASE_STATE
    state = read_json(state_path, {"done": []})
    for name, step in STEPS:
        if name in state["done"]:
            continue
        log(f"base step: {name}")
        step(layout)
        state["done"].append(name)
        write_json(state_path, state)
    log("base ready")


if __name__ == "__main__":
    sys.exit("run apply.py --stage base")
