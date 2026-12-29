"""The program without an installer, as two archives (`docs/guides/portable.md`): `portable` with the manager, and `cli`
with the service, the command line and the MCP server alone. Both keep their data in the folder `Luzarix Browser Data`
beside the programs while it is there (`service/crates/platform/lb-platform/src/paths.rs`).
"""

from __future__ import annotations

import zipfile
from pathlib import Path

from program_files import command_line_name, portable_name
from program_version import REPO

TOP = "Luzarix Browser"
DATA = "Luzarix Browser Data"
MANAGER = "Luzarix Browser.exe"
NOTICES = ("LICENSE", "NOTICE")
GUIDE = "https://github.com/Luzarix/Luzarix-Browser/blob/main/docs/guides/portable.md"

IN_DATA = """\
Profiles, settings and the browser engine are kept in this folder, beside the program.

Whoever has this folder has your profiles with their signed-in sites.

To keep the data in your Windows account instead, as the installed program does, delete this folder before the first
start.
"""
PORTABLE = """\
Luzarix Browser {version}, portable

Open "Luzarix Browser.exe". The browser engine (about 210 MB) is downloaded at the first start.

Everything is kept in the folder "Luzarix Browser Data" beside the program. To take it to another disk or computer,
close the profiles and the manager, wait a few seconds and move the whole folder. Whoever has it has your profiles with
their signed-in sites.

The program updates itself. Guide: {guide}
"""
COMMAND_LINE = """\
Luzarix Browser {version}, command line

The browser for your own programs, without the manager:

    lbctl engines install
    lbctl profiles create Shop --os windows --country DE
    lbctl profiles start Shop --wait
    lbctl profiles cdp Shop

The last line prints the address for Playwright and Puppeteer. "lbctl --help" lists the other commands.

    lbctl.exe    the command line
    lbd.exe      the service, started by itself when it is needed
    lb-mcp.exe   the MCP server for AI assistants

Everything is kept in the folder "Luzarix Browser Data" beside the programs. The engine updates itself; the programs are
updated by unpacking a newer archive over them.

Guide: {guide}
"""


def write(path: Path, version: str, text: str, programs: dict[str, Path]) -> Path:
    """One archive: a folder with the programs, a word about them, the notices and the folder of the data."""
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name, program in programs.items():
            archive.write(program, f"{TOP}/{name}")
        for name in NOTICES:
            archive.write(REPO / name, f"{TOP}/{name}.txt")
        archive.writestr(f"{TOP}/README.txt", _lines(text.format(version=version, guide=GUIDE)))
        archive.writestr(f"{TOP}/{DATA}/README.txt", _lines(IN_DATA))
    return path


def _lines(text: str) -> bytes:
    """With the line ends of Windows, which its oldest editors need."""
    return text.replace("\n", "\r\n").encode("utf-8")


def build(out: Path, version: str, manager: Path, programs: list[Path]) -> list[Path]:
    """Both archives in `out`; `programs` are those of the service."""
    own = {program.name: program for program in programs}
    return [write(out / portable_name(version), version, PORTABLE, {MANAGER: manager, **own}),
            write(out / command_line_name(version), version, COMMAND_LINE, own)]
