"""The files of a version that people download, and how a program finds the one it updates itself with: `platforms` of
`updates.json` as Tauri's updater reads it (`docs/development/installer.md`).
"""

from __future__ import annotations

from pathlib import Path

import program_key

INSTALLED = "windows-x86_64"           # the entry an installed copy looks for
UNPACKED = "windows-x86_64-portable"   # the entry of an unpacked one (apps/manager/src-tauri/src/program/updates.rs)


def installer_name(version: str) -> str:
    return f"Luzarix-Browser-{version}-setup.exe"


def portable_name(version: str) -> str:
    return f"Luzarix-Browser-{version}-portable.zip"


def command_line_name(version: str) -> str:
    return f"Luzarix-Browser-{version}-cli.zip"


def names(version: str) -> list[str]:
    """Every file of the program in a release."""
    return [installer_name(version), portable_name(version), command_line_name(version)]


def updating(version: str) -> dict[str, str]:
    """The file each kind of copy updates itself with. The command line has nobody who would look for one."""
    return {INSTALLED: installer_name(version), UNPACKED: portable_name(version)}


def platforms(folder: Path, version: str, base: str, seed: bytes) -> dict[str, dict]:
    """`platforms` for the files in `folder` that will lie at `base`, signed with the update key of `seed`."""
    key = program_key.update_key(seed)
    return {platform: {"signature": program_key.signature_text(key, (folder / name).read_bytes(), name, version),
                       "url": f"{base}/{name}"} for platform, name in updating(version).items()}


def problems(found: dict[str, dict], folder: Path, version: str, base: str, public: bytes) -> list[str]:
    """What a program would stumble over in `platforms`."""
    wrong = []
    for platform, name in updating(version).items():
        entry = found.get(platform)
        if not entry or entry["url"] != f"{base}/{name}" or not (folder / name).exists():
            wrong.append(f"{platform} does not announce {name} of this release")
        elif program_key.signed_version(public, entry["signature"], (folder / name).read_bytes()) != version:
            wrong.append(f"the signature of {name} does not hold for version {version}")
    return wrong
