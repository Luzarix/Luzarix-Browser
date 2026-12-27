"""The libraries a Windows program asks for when it starts. Two kinds are not on every Windows, and a program that needs
one that is not there does not start at all: Microsoft's Visual C++ runtime, which other programs bring, and Media
Foundation, which Windows Server and the "N" editions come without. The computers of GitHub have both, so no trial there
notices. Libraries a program loads later (by hand or delayed) are its own matter.
"""

from __future__ import annotations

import re
import struct
from collections.abc import Iterable
from pathlib import Path

NOT_EVERYWHERE = re.compile(r"(vcruntime|msvcp|msvcr|vcomp|concrt|vccorlib|mfc)\d+|ucrtbased|mf(plat|readwrite|core)?\.dll",
                            re.IGNORECASE)
# Places in a 64-bit program: the header's offset, the number of sections, the table of imports; one section, one entry.
HEADER, SECTIONS, OPTIONAL_SIZE, OPTIONAL, IMPORTS = 0x3C, 6, 20, 24, 120
SECTION, IMPORT = 40, 20


def libraries(program: bytes) -> list[str]:
    """The names of the libraries `program` (a 64-bit executable) cannot start without."""
    header = struct.unpack_from("<I", program, HEADER)[0]
    if program[header:header + 4] != b"PE\0\0":
        raise ValueError("not a Windows program")
    optional = header + OPTIONAL
    first = optional + struct.unpack_from("<H", program, header + OPTIONAL_SIZE)[0]
    count = struct.unpack_from("<H", program, header + SECTIONS)[0]
    sections = [struct.unpack_from("<4I", program, first + SECTION * at + 8) for at in range(count)]

    def place(address: int) -> int:
        for size, begins, stored, at in sections:
            if begins <= address < begins + max(size, stored):
                return address - begins + at
        raise ValueError(f"no section holds the address {address:#x}")

    found: list[str] = []
    table = struct.unpack_from("<I", program, optional + IMPORTS)[0]
    at = place(table) if table else None
    while at is not None and (name := struct.unpack_from("<I", program, at + 12)[0]):
        begins = place(name)
        found.append(program[begins:program.index(b"\0", begins)].decode("ascii"))
        at += IMPORT
    return found


def check(programs: Iterable[Path]) -> None:
    """Ends the build when a program needs a library that is not on every Windows."""
    for program in programs:
        missing = [name for name in libraries(program.read_bytes()) if NOT_EVERYWHERE.match(name)]
        if missing:
            raise SystemExit(f"{program.name} does not start on every Windows: it needs {', '.join(missing)}")
