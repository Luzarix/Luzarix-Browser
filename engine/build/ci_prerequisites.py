"""Makes a hosted Windows runner ready for a Chromium build: installs what `vs_env.missing_prerequisites` finds missing
(C++ ATL/MFC, the Windows 11 SDK Chromium pins, Debugging Tools for Windows). A runner is thrown away after the job, so
these are not changes to anyone's computer; on a developer's computer use `windows/prerequisites.ps1`, which asks first.

Usage: python engine/build/ci_prerequisites.py
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path

from common import log
from vs_env import missing_prerequisites, visual_studio

SDK_SETUP_URL = ("https://download.microsoft.com/download/38ab8f6d-3676-4860-ae84-3361308b9d7f/"
                 "KIT_BUNDLE_WINDOWSSDK_MEDIACREATION/winsdksetup.exe")
SDK_FEATURES = ["OptionId.DesktopCPPx64", "OptionId.WindowsDesktopDebuggers", "OptionId.SigningTools"]
INSTALLER = Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")) / (
    r"Microsoft Visual Studio\Installer\setup.exe")
DONE = (0, 3010)   # 3010: done, a restart would finish it (nothing here needs one)


def run_installer(command: list[str]) -> None:
    log(" ".join(command))
    code = subprocess.run(command, check=False).returncode
    if code not in DONE:
        raise SystemExit(f"{Path(command[0]).name} failed with exit code {code}")


def install_atl(install: Path) -> None:
    run_installer([str(INSTALLER), "modify", "--installPath", str(install), "--add",
                   "Microsoft.VisualStudio.Component.VC.ATLMFC", "--quiet", "--norestart", "--noUpdateInstaller"])


def install_sdk() -> None:
    with tempfile.TemporaryDirectory() as folder:
        setup = Path(folder) / "winsdksetup.exe"
        urllib.request.urlretrieve(SDK_SETUP_URL, setup)
        run_installer([str(setup), "/features", *SDK_FEATURES, "/q", "/norestart", "/ceip", "off"])


def main() -> int:
    install = visual_studio()
    missing = missing_prerequisites(install)
    log(f"Visual Studio {install}; missing: {missing or 'nothing'}")
    if any("ATL" in item for item in missing):
        install_atl(install)
    if any("SDK" in item or "Debugging" in item for item in missing):
        install_sdk()
    still = missing_prerequisites(install)
    if still:
        raise SystemExit(f"still missing: {still}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
