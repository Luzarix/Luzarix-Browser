"""The libraries a Windows program asks for when it starts. Microsoft's Visual C++ runtime is no part of Windows: on a
computer where no other program brought it, a program that needs it does not start at all. The computers of GitHub have
it, so no trial there notices.
"""

from __future__ import annotations

import re
import struct
from collections.abc import Iterable, Iterator
from pathlib import Path

NOT_IN_WINDOWS = re.compile(r"(vcruntime|msvcp|msvcr|vcomp|concrt|vccorlib|mfc)\d+|ucrtbased", re.IGNORECASE)
# Places in a 64-bit program: the header's offset, the number of sections, the directories, one section and one entry.
HEADER, SECTIONS, OPTIONAL_SIZE, OPTIONAL, DIRECTORIES = 0x3C, 6, 20, 24, 112
SECTION, IMPORT, DELAYED_IMPORT = 40, 20, 32


def libraries(program: bytes) -> list[str]:
    """The names of the libraries `program` (a 64-bit executable) imports, the delayed ones too."""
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

    def names(directory: int, entry: int, name_at: int) -> Iterator[str]:
        table = struct.unpack_from("<I", program, optional + DIRECTORIES + 8 * directory)[0]
        at = place(table) if table else None
        while at is not None and (name := struct.unpack_from("<I", program, at + name_at)[0]):
            begins = place(name)
            yield program[begins:program.index(b"\0", begins)].decode("ascii")
            at += entry

    return [*names(1, IMPORT, 12), *names(13, DELAYED_IMPORT, 4)]


def check(programs: Iterable[Path]) -> None:
    """Ends the build when a program needs a library Windows does not have."""
    for program in programs:
        missing = [name for name in libraries(program.read_bytes()) if NOT_IN_WINDOWS.match(name)]
        if missing:
            raise SystemExit(f"{program.name} does not start on a clean Windows: it needs {', '.join(missing)}")
