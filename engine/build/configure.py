"""Configures a build of the prepared tree: writes `out/<config>/args.gn` (ungoogled-chromium flags, its Windows flags,
then our `gn_args/windows_x64_<config>.gn`), bootstraps GN, runs `gn gen`, and builds the Rust helpers Chromium needs
(bindgen, Crubit's cc_bindings_from_rs) when they are missing — the steps of ungoogled-chromium-windows.

Usage: python engine/build/configure.py [--root <work root>] [--config dev|official]
"""

from __future__ import annotations

import argparse
import importlib.util
import shutil
import sys
from pathlib import Path

from common import Layout, layout_for, log, run
from vs_env import build_env, missing_prerequisites, visual_studio

GN_ARGS = Path(__file__).resolve().parent / "gn_args"


def libclang_lines(layout: Layout) -> str:
    """Where V8's metagen finds libclang and its Python bindings (the `clang` package)."""
    spec = importlib.util.find_spec("clang")
    if spec is None or not spec.submodule_search_locations:
        raise SystemExit("the Python package `clang` is needed (pip install clang, matching the LLVM version)")
    bindings = Path(list(spec.submodule_search_locations)[0]).parent
    libclang = layout.src / "third_party" / "llvm-build" / "Release+Asserts" / "bin" / "libclang.dll"
    return (f'v8_metagen_libclang_so="{libclang.resolve().as_posix()}"\n'
            f'v8_metagen_libclang_bindings_dir="{bindings.resolve().as_posix()}"\n')


def compose_args(layout: Layout, config: str) -> str:
    parts = [
        (layout.ungoogled / "flags.gn").read_text(encoding="utf-8"),
        (layout.ungoogled_windows / "flags.windows.gn").read_text(encoding="utf-8"),
        "chrome_pgo_phase=0\n",
        (GN_ARGS / f"windows_x64_{config}.gn").read_text(encoding="utf-8"),
        libclang_lines(layout),
    ]
    return "\n".join(part.rstrip("\n") + "\n" for part in parts)


def write_args(layout: Layout, config: str) -> bool:
    """Writes args.gn only when it changes (a changed args.gn makes ninja regenerate the build)."""
    out = layout.out(config)
    out.mkdir(parents=True, exist_ok=True)
    args_gn = out / "args.gn"
    text = compose_args(layout, config)
    if args_gn.exists() and args_gn.read_text(encoding="utf-8") == text:
        return False
    args_gn.write_text(text, encoding="utf-8")
    return True


def build_rust_helpers(layout: Layout, env: dict) -> None:
    src = layout.src
    if not (src / "third_party" / "rust-toolchain" / "bin" / "bindgen.exe").exists():
        run([sys.executable, src / "tools" / "rust" / "build_bindgen.py", "--skip-test"], cwd=src, env=env)
    crubit = src / "third_party" / "rust-toolchain" / "crubit"
    exe = crubit / "bin" / "cc_bindings_from_rs.exe"
    if exe.exists():
        return
    rust_bin = (src / "third_party" / "rust-toolchain" / "bin").resolve()
    target = (src / "out" / "crubit").resolve()
    cargo_env = dict(env, RUSTC=str(rust_bin / "rustc.exe"), CARGO_HOME=str(target / "cargo_home"),
                     RUSTFLAGS="-Ctarget-feature=+crt-static")
    manifest = (crubit / "lib" / "third_party" / "crubit" / "Cargo.toml").resolve()
    run([rust_bin / "cargo.exe", "build", "--release", "--locked", "-p", "cc_bindings_from_rs", "--bin",
         "cc_bindings_from_rs", "--manifest-path", manifest, "--target-dir", target], cwd=src, env=cargo_env)
    exe.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(target / "release" / "cc_bindings_from_rs.exe", exe)
    for dll in rust_bin.glob("*.dll"):
        shutil.copy2(dll, exe.parent / dll.name)


def place_tools(layout: Layout, gn: Path) -> None:
    """Puts gn and clang-format where a gclient checkout has them (`buildtools/win/`): build actions look there (V8
    metagen runs `gn desc`, Blink's binding generator formats with clang-format). A stray file in place of the folder
    (a tool copied there while the folder was missing) is moved into it."""
    folder = layout.src / "buildtools" / "win"
    if folder.is_file():
        stray = folder.with_name("win.stray")
        folder.replace(stray)
        folder.mkdir()
        stray.replace(folder / "clang-format.exe")
    folder.mkdir(parents=True, exist_ok=True)
    clang_format = layout.src / "third_party" / "llvm-build" / "Release+Asserts" / "bin" / "clang-format.exe"
    for source, name in [(gn, "gn.exe"), (clang_format, "clang-format.exe")]:
        target = folder / name
        if source.is_file() and not target.exists():
            shutil.copy2(source, target)


def configure(layout: Layout, config: str) -> None:
    missing = missing_prerequisites(visual_studio())
    if missing:
        lines = "\n  - ".join(missing)
        raise SystemExit(f"this computer lacks what Chromium needs:\n  - {lines}\n"
                         "install them once with engine/build/windows/prerequisites.ps1 (asks for admin rights)")
    env = build_env()
    changed = write_args(layout, config)
    out = layout.out(config)
    gn = out / "gn.exe"
    if not gn.exists():
        run([sys.executable, "tools/gn/bootstrap/bootstrap.py", "-o", gn, "--skip-generate-buildfiles"],
            cwd=layout.src, env=env)
    place_tools(layout, gn)
    if changed or not (out / "build.ninja").exists():
        run([gn, "gen", out, "--fail-on-unused-args", f"--script-executable={sys.executable}"], cwd=layout.src, env=env)
    build_rust_helpers(layout, env)
    log(f"configured: {out}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", help="engine work root")
    parser.add_argument("--config", choices=["dev", "official"], default="dev")
    args = parser.parse_args(argv)
    configure(layout_for(args.root), args.config)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
