"""Tries the archives (`ci/program_archives.py`) on the temporary Windows machine of a GitHub job: from a disk formatted
like a USB stick, away from the data of an installed program, moved to another place, and updated.

Usage: python ci/program_try_archives.py run <folder>             the folder is an output of `ci/program_build.py`
       python ci/program_try_archives.py update <older> <newer>   both built with `--trial` (`program_running.ENDPOINT`)
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

import program_files
import program_windows
from program_archives import DATA, MANAGER, TOP
from program_build import UPDATES
from program_running import Program, close, downloads, expect, only_on_a_temporary_machine, serve, wait_for

LOCAL = Path(os.environ.get("LOCALAPPDATA", "."))
STICK = "P:\\"
# A disk in a file, with the file system USB sticks come with: no access lists, no hard links.
MAKE_STICK = """\
create vdisk file="{file}" maximum=2048 type=expandable
attach vdisk
create partition primary
format fs=exfat quick label=STICK
assign letter=P
"""
QUIET = 60   # seconds in which a copy without a window and without running profiles has to end
PROFILE = "Carried along"


def stick(folder: Path) -> Path:
    script = folder / "stick.txt"
    script.write_text(MAKE_STICK.format(file=folder / "stick.vhdx"), encoding="ascii")
    subprocess.run(["diskpart", "/s", str(script)], check=True, timeout=300)
    return Path(STICK)


def unpack(archive: Path, folder: Path) -> Program:
    with zipfile.ZipFile(archive) as opened:
        opened.extractall(folder)
    return Program(folder / TOP, MANAGER)


def left_outside() -> list[str]:
    """What a portable copy must not leave in the user's folder."""
    return [path.name for path in LOCAL.iterdir() if "luzarix" in path.name.lower()]


def opened_in_the_archive(program: Program, work: Path) -> None:
    """Windows unpacks a program that is opened inside an archive alone. It has to say so, and not to show the profiles
    of an installed program."""
    installed, alone = LOCAL / "Programs" / TOP, work / "alone"
    installed.mkdir(parents=True, exist_ok=True)
    alone.mkdir()
    shutil.copy(program.folder / "lbd.exe", installed)
    manager = subprocess.Popen([shutil.copy(program.folder / MANAGER, alone)])
    wait_for("a program without the others beside it says so",
             lambda: program_windows.windows(manager.pid, program_windows.MESSAGE_CLASS))
    expect("it starts no service", not program_windows.processes("lbd.exe"))
    manager.kill()
    shutil.rmtree(installed)


def names(program: Program) -> list[str]:
    listed = program.lbctl("profiles", "list", start=True)
    return [profile["name"] for profile in listed["profiles"]]


def ends(program: Program) -> None:
    wait_for("its service ends by itself", lambda: program.service_version() is None, QUIET)


def try_run(folder: Path, work: Path) -> None:
    version = next(folder.glob("*-setup.exe")).name.removeprefix("Luzarix-Browser-").removesuffix("-setup.exe")
    before = left_outside()
    portable = unpack(folder / program_files.portable_name(version), stick(work))
    opened_in_the_archive(portable, work)
    manager = portable.start()
    info = portable.lbctl("service", "info")
    expect("the service of the copy runs", info["version"] == version)
    expect("the data are beside the program", Path(info["data_dir"]) == portable.folder / DATA)
    expect("a profile is created", portable.lbctl("profiles", "create", PROFILE))
    other = unpack(folder / program_files.command_line_name(version), work / "cli")
    expect("another copy has a service and profiles of its own", names(other) == [])
    close(manager)
    ends(portable)
    ends(other)
    expect(f"nothing is left in the user's folder {left_outside()}", left_outside() == before)
    moved = Program(work / "moved" / TOP, MANAGER)
    shutil.copytree(portable.folder, moved.folder)
    expect("the profile came along to another disk", names(moved) == [PROFILE])
    ends(moved)
    shutil.rmtree(moved.folder / DATA)
    expect("without the folder of the data they are the user's", names(moved) == [])
    expect("they are in the user's folder", (LOCAL / TOP).is_dir())
    moved.lbctl("service", "shutdown")


def try_update(older: Path, newer: Path, work: Path) -> None:
    version = json.loads((newer / UPDATES).read_text(encoding="utf-8"))["version"]
    archive = program_files.portable_name(version)
    program = unpack(next(older.glob("*-portable.zip")), stick(work))
    serve(newer)
    manager = program.start()
    before = program.service_version()
    expect(f"{version} is newer than {before}", version != before)
    expect("a profile is created", program.lbctl("profiles", "create", PROFILE))
    downloads(archive)
    expect("nothing is replaced while the manager runs", not list(program.folder.glob("*.old")))
    close(manager)
    expect("the older programs gave way when the manager closed", list(program.folder.glob("lbd.exe.*.old")))
    ends(program)
    manager = program.start()
    expect("the new service runs", program.service_version() == version)
    expect("the profile is still there", names(program) == [PROFILE])
    wait_for("what was replaced is deleted", lambda: not list(program.folder.glob("*.old")), 60)
    close(manager)
    ends(program)


def main(arguments: list[str]) -> int:
    only_on_a_temporary_machine()
    folders = [Path(argument).resolve() for argument in arguments[1:]]
    trials = {("run", 1): try_run, ("update", 2): try_update}
    trial = trials.get((arguments[0] if arguments else "", len(folders)))
    if trial is None:
        raise SystemExit(__doc__)
    trial(*folders, Path(tempfile.mkdtemp()))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
