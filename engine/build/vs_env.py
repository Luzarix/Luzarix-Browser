"""The Visual Studio build environment for Chromium's tools (Windows).

Chromium is built with its own clang, but needs Visual Studio's headers, libraries and tools. The environment is
taken from `vcvars64.bat` of the newest Visual Studio (Build Tools included) and extended with what Chromium's
`vs_toolchain.py` looks for: `DEPOT_TOOLS_WIN_TOOLCHAIN=0` (use the local toolchain) and `vs2026_install`, because
Chromium only searches Program Files for Visual Studio 2026 while Build Tools install into Program Files (x86).
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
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


WINDOWS_KITS = Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")) / "Windows Kits" / "10"
SDK_VERSION = "10.0.28000.0"


def missing_prerequisites(install: Path, kits: Path = WINDOWS_KITS) -> list[str]:
    """What Chromium needs that this computer lacks (installed by `engine/build/windows/prerequisites.ps1`)."""
    missing = []
    default = install / "VC" / "Auxiliary" / "Build" / "Microsoft.VCToolsVersion.default.txt"
    toolset = default.read_text(encoding="utf-8").strip() if default.exists() else ""
    if not (install / "VC" / "Tools" / "MSVC" / toolset / "atlmfc" / "include" / "atlbase.h").exists():
        missing.append("Visual Studio component C++ ATL/MFC (Microsoft.VisualStudio.Component.VC.ATLMFC)")
    if not (kits / "Include" / SDK_VERSION / "um" / "windows.h").exists():
        missing.append(f"Windows 11 SDK {SDK_VERSION} (Microsoft.VisualStudio.Component.Windows11SDK.28000)")
    if not (kits / "Debuggers" / "x64" / "dbghelp.dll").exists():
        missing.append("Debugging Tools for Windows (Windows SDK feature OptionId.WindowsDesktopDebuggers)")
    return missing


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
    return with_python_first(env)


def with_python_first(env: dict[str, str]) -> dict[str, str]:
    """`python3` must be this Python: otherwise Windows finds the Microsoft Store stub (`WindowsApps/python3.exe`,
    exit code 9009) when gn and the build call `python3`. A `python3.exe` copy of the running interpreter goes next
    to it (a venv launcher works under any name) and its folder first on PATH."""
    folder = Path(sys.executable).parent
    alias = folder / "python3.exe"
    if not alias.exists() and Path(sys.executable).name.lower() == "python.exe":
        shutil.copy2(sys.executable, alias)
    key = next((k for k in env if k.upper() == "PATH"), "PATH")
    env[key] = os.pathsep.join([str(folder), env.get(key, "")])
    return env
