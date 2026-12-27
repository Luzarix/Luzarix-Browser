"""Asks the antivirus of Windows about what we give to people: a program it takes for a virus is deleted from their
computers without a question. Run on GitHub's computers, before anything is published.

Usage: python ci/virus_check.py <file or folder> ...
Microsoft Defender gets its newest signatures, has to recognise the harmless test file every antivirus knows (a scan
that finds nothing there proves nothing), and then looks at each path without changing it. Exit code 1 when it names a
threat. A false alarm is reported to Microsoft as the maker of the file: docs/ci.md, "When an antivirus is wrong".
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable
from pathlib import Path

# EICAR's test file, in two halves: written whole, this script would be taken for a virus itself.
HARMLESS = ("X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR-STANDARD-", "ANTIVIRUS-TEST-FILE!$H+H*")
THREAT = re.compile(r"^\s*Threat\s*:\s*(.+?)\s*$", re.MULTILINE)
CLEAN = "found no threats"
SCAN_SECONDS = 20 * 60

Runner = Callable[[list[str]], str]


def defender() -> Path:
    """The newest `MpCmdRun.exe`: updates of Defender lie beside the one Windows came with."""
    updates = Path(os.environ.get("ProgramData", "C:/ProgramData")) / "Microsoft/Windows Defender/Platform"
    first = Path(os.environ.get("ProgramFiles", "C:/Program Files")) / "Windows Defender/MpCmdRun.exe"
    found = sorted(updates.glob("*/MpCmdRun.exe"), key=lambda path: version(path.parent.name))
    for path in [*reversed(found), first]:
        if path.exists():
            return path
    raise SystemExit("this computer has no Microsoft Defender")


def version(name: str) -> list[int]:
    return [int(number) for number in re.findall(r"\d+", name)]


def run(arguments: list[str]) -> str:
    done = subprocess.run([str(defender()), *arguments], capture_output=True, encoding="utf-8", errors="replace",
                          timeout=SCAN_SECONDS)
    return done.stdout + done.stderr


def threats(path: Path, ask: Runner) -> list[str]:
    """What Defender calls `path`; without remediation it looks into archives and heeds no exclusions."""
    said = ask(["-Scan", "-ScanType", "3", "-File", str(path), "-DisableRemediation"])
    named = sorted(set(THREAT.findall(said)))
    if not named and CLEAN not in said:
        raise SystemExit(f"Defender did not look at {path}:\n{said.strip()}")
    return named


def sees_viruses(ask: Runner) -> bool:
    with tempfile.TemporaryDirectory() as folder:
        sample = Path(folder) / "sample.txt"
        sample.write_text("".join(HARMLESS), encoding="ascii")
        return bool(threats(sample, ask))


def check(paths: list[Path], ask: Runner = run) -> int:
    missing = [str(path) for path in paths if not path.exists()]
    if missing or not paths:
        raise SystemExit(f"nothing to look at: {', '.join(missing) or 'no path given'}")
    print(ask(["-SignatureUpdate"]).strip().splitlines()[-1:], flush=True)
    if not sees_viruses(ask):
        raise SystemExit("Defender does not recognise the test file: its answers mean nothing here")
    alarms = 0
    for path in paths:
        begun = time.monotonic()
        named = threats(path, ask)
        alarms += bool(named)
        print(f"{path.name}: {', '.join(named) or 'clean'} ({time.monotonic() - begun:.0f} s)", flush=True)
    return 1 if alarms else 0


if __name__ == "__main__":
    sys.exit(check([Path(argument).resolve() for argument in sys.argv[1:]]))
