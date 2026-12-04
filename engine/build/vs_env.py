"""The Visual Studio build environment for Chromium's tools (Windows).

Chromium is built with its own clang, but needs Visual Studio's headers, libraries and tools. The environment is
taken from `vcvars64.bat` of the newest Visual Studio (Build Tools included) and extended with what Chromium's
`vs_toolchain.py` looks for: `DEPOT_TOOLS_WIN_TOOLCHAIN=0` (use the local toolchain) and `vs2026_install`, because
Chromium only searches Program Files for Visual Studio 2026 while Build Tools install into Program Files (x86).
"""

from __future__ import annotations

import os
import subprocess
from pathlib import Path

VSWHERE = Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")) / (
    r"Microsoft Visual Studio\Installer\vswhere.exe"
)


def visual_studio() -> Path:
    """Installation folder of the newest Visual Studio (any product, Build Tools included)."""
    result = subprocess.run(
        [str(VSWHERE), "-latest", "-products", "*", "-prerelease", "-property", "installationPath"],
        check=True, capture_output=True, text=True,
    )
    path = result.stdout.strip().splitlines()[0] if result.stdout.strip() else ""
    if not path:
        raise SystemExit("no Visual Studio found (vswhere)")
    return Path(path)


def parse_set_output(text: str) -> dict[str, str]:
    """Environment from the output of `set`."""
    env = {}
    for line in text.splitlines():
        name, sep, value = line.partition("=")
        if sep and name and not name.startswith("="):
            env[name] = value
    return env


def build_env() -> dict[str, str]:
    """The current environment plus the Visual Studio x64 build environment."""
    install = visual_studio()
    vcvars = install / "VC" / "Auxiliary" / "Build" / "vcvars64.bat"
    if not vcvars.exists():
        raise SystemExit(f"vcvars64.bat not found: {vcvars} (Visual Studio C++ tools missing)")
    result = subprocess.run(f'cmd /d /s /c ""{vcvars}" >nul && set"', shell=True, check=True,
                            capture_output=True, text=True)
    env = parse_set_output(result.stdout)
    env["DEPOT_TOOLS_WIN_TOOLCHAIN"] = "0"
    env["vs2026_install"] = str(install)
    env["GYP_MSVS_OVERRIDE_PATH"] = str(install)
    return env
