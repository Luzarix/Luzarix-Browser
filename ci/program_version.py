"""One version for the whole program: the service workspace (`lbd`, `lbctl`, `lb-mcp`) and the manager are installed and
updated together, so they carry the same version. Tauri takes the installer's version from the manager's crate.

Usage: python ci/program_version.py               prints the version; exit code 1 when the two differ
       python ci/program_version.py set <version>  writes it into both, and into their lock files
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
MANIFESTS = ("service/Cargo.toml", "apps/manager/src-tauri/Cargo.toml")
VERSION = re.compile(r'^version = "([^"]+)"$', re.M)
WANTED = re.compile(r"^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$")


def versions(root: Path = REPO) -> dict[str, str]:
    found = {}
    for name in MANIFESTS:
        match = VERSION.search((root / name).read_text(encoding="utf-8"))
        if not match:
            raise SystemExit(f"{name}: no version")
        found[name] = match[1]
    return found


def version(root: Path = REPO) -> str:
    found = versions(root)
    if len(set(found.values())) != 1:
        raise SystemExit("the program has one version (ci/program_version.py set): "
                         + ", ".join(f"{name} {value}" for name, value in found.items()))
    return next(iter(found.values()))


def write(wanted: str, root: Path = REPO) -> None:
    if not WANTED.match(wanted):
        raise SystemExit(f"not a version: {wanted}")
    for name in MANIFESTS:
        path = root / name
        text = VERSION.sub(f'version = "{wanted}"', path.read_text(encoding="utf-8"), count=1)
        path.write_bytes(text.encode("utf-8"))


def lock(root: Path = REPO) -> None:
    for name in MANIFESTS:
        subprocess.run(["cargo", "update", "--workspace", "--quiet"], cwd=(root / name).parent, check=True)


def main(arguments: list[str]) -> int:
    if arguments[:1] == ["set"] and len(arguments) == 2:
        write(arguments[1])
        lock()
    elif arguments:
        raise SystemExit(__doc__)
    print(version())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
