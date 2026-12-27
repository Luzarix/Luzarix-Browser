"""Rebase of the Luzarix series onto another Chromium version (WU-A-09): the steps the release pipeline reuses.

`next`   — the newest stable Chrome for Windows and the newest ungoogled-chromium tag.
`sparse` — a rehearsal without a second tree: the files the series touches, from the new version's tarball through
           the pinned ungoogled-chromium layer (`rebase_sparse.py`), then the series; per patch whether it applies,
           with offsets, fuzz and failed hunks; conflicts per patch folder; the footprint. `--verify` (with the pinned
           version) compares the rebuilt files with the tree's pristine copies, which proves the method. The base
           (`<out>/base`) is kept: conflicts are resolved against it.
`refresh` — after a move: each patch applied in order to `<out>/base` and written again as an exact diff
           (`rebase_refresh.py`); a resolved conflict is a replacement patch at the same path under `<out>/patches/`.
The full move: new pins (ungoogled-chromium at the new tag), `sparse --to <new>`, resolve conflicts, `refresh`, then
`dev.ps1` (fetch, apply, configure, build) on a fresh tree and the engine checks. The work root holds one tree.

Usage: python engine/build/rebase.py next
       python engine/build/rebase.py sparse --to <version> --out <folder> [--verify]
       python engine/build/rebase.py refresh --out <folder>
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

from apply_base import PATCH_RELATIVE
from apply_series import series_patches, touched_files
from common import ENGINE, UNGOOGLED_URL, Layout, find_patch, layout_for, log, work_root
from fetch import fetch_tarball
from rebase_sparse import apply_ungoogled_layer, extract_files, substitute_domains
from rebase_refresh import refreshed, write_series

PATCHES = ENGINE / "patches"
RELEASES = ("https://versionhistory.googleapis.com/v1/chrome/platforms/win64/channels/stable/versions/all/releases"
            "?filter=endtime=none&order_by=version%20desc&pageSize=50")
# The share of all installations a version must have reached. Google gives a new one to a few in a thousand first, and a
# profile that claims it then stands out.
WIDESPREAD = 0.5
HUNK = re.compile(r"Hunk #\d+ (succeeded|FAILED) at \d+(?: with fuzz (\d+))?(?: \(offset (-?\d+) lines?\))?")


def widespread(releases: list[dict]) -> str:
    """The newest of the versions Google gives out now that most people have."""
    return max((release["version"] for release in releases if release.get("fraction", 0) >= WIDESPREAD),
               key=lambda version: [int(part) for part in version.split(".")])


def stable_chrome() -> str:
    with urllib.request.urlopen(RELEASES) as response:
        return widespread(json.loads(response.read().decode("utf-8"))["releases"])


def next_versions() -> dict:
    stable = stable_chrome()
    tags = subprocess.run(["git", "ls-remote", "--tags", UNGOOGLED_URL], capture_output=True, text=True).stdout
    versions = sorted({m for m in re.findall(r"refs/tags/(\d+\.\d+\.\d+\.\d+-\d+)", tags)},
                      key=lambda tag: [int(part) for part in re.split(r"[.-]", tag)])
    return {"chrome_stable": stable, "ungoogled_latest": versions[-1] if versions else None}


def created_files(patches: list[Path]) -> set[str]:
    """Files the series creates (`--- /dev/null`)."""
    created = set()
    for patch in patches:
        lines = patch.read_text(encoding="utf-8").splitlines()
        for first, second in zip(lines, lines[1:]):
            if first.startswith("--- /dev/null") and second.startswith("+++ "):
                created.add(re.sub(r"^\+\+\+ (b/)?", "", second).split("\t")[0].strip())
    return created


def apply_own(tree: Path, patches: list[Path], patch_bin: str) -> list[dict]:
    """Applies the series in order; per patch: hunks, exact, offset, fuzz, failed, missing files."""
    results = []
    for patch in patches:
        text = patch.read_text(encoding="utf-8")
        outcome = subprocess.run([patch_bin, "-p1", "--forward", "--batch", "--no-backup-if-mismatch",
                                  "--reject-file=-", "-d", str(tree), "-i", str(patch)], capture_output=True,
                                 text=True)
        output = outcome.stdout + outcome.stderr
        hunks = sum(1 for line in text.splitlines() if line.startswith("@@"))
        reported = HUNK.findall(output)
        failed = sum(1 for kind, _, _ in reported if kind == "FAILED")
        fuzz = sum(1 for kind, f, _ in reported if kind == "succeeded" and f)
        offset = sum(1 for kind, f, o in reported if kind == "succeeded" and o and not f)
        results.append({"patch": patch.relative_to(PATCHES).as_posix(), "applies": outcome.returncode == 0,
                        "hunks": hunks, "exact": hunks - len(reported), "offset": offset, "fuzz": fuzz,
                        "failed": failed, "missing_files": output.count("can't find file to patch"),
                        "output": output[-2000:] if outcome.returncode else ""})
    return results


def by_folder(results: list[dict]) -> dict:
    folders: dict = {}
    for result in results:
        folder = result["patch"].split("/")[1]
        entry = folders.setdefault(folder, {"patches": 0, "conflicting": 0, "failed_hunks": 0, "fuzz_or_offset": 0})
        entry["patches"] += 1
        entry["conflicting"] += 0 if result["applies"] else 1
        entry["failed_hunks"] += result["failed"]
        entry["fuzz_or_offset"] += result["fuzz"] + result["offset"]
    return folders


def patch_binary(pinned: Layout) -> str:
    return find_patch(pinned.src / PATCH_RELATIVE)


def refresh(out: Path) -> list[str]:
    """Writes the series again, exact against `<out>/base`; returns the names of the patches that changed."""
    patches = series_patches(PATCHES)
    texts = refreshed(out / "base", patches, PATCHES, out / "patches", out / "refresh", patch_binary(layout_for(None)))
    return write_series(texts)


def sparse(version: str, out: Path, verify: bool) -> dict:
    started = time.monotonic()
    pinned = layout_for(None)
    tarball = fetch_tarball(Layout(work_root(None), version), version)
    patches = series_patches(PATCHES)
    created = created_files(patches)
    files = sorted(touched_files(patches) - created)
    tree = out / "src"
    shutil.rmtree(tree, ignore_errors=True)
    absent = extract_files(tarball, version, files, tree)
    patch_bin = patch_binary(pinned)
    layer = apply_ungoogled_layer(pinned, tree, set(files), patch_bin)
    substitute_domains(pinned, tree)
    differ = []
    if verify:
        pristine = pinned.state / "pristine"
        differ = [rel for rel in files if (tree / rel).exists() and (pristine / rel).exists()
                  and (tree / rel).read_bytes() != (pristine / rel).read_bytes()]
    # The base the series is applied to, kept for whoever resolves the conflicts.
    shutil.rmtree(out / "base", ignore_errors=True)
    shutil.copytree(tree, out / "base")
    own = apply_own(tree, patches, patch_bin)
    sys.path.insert(0, str(ENGINE.parent / "ci"))
    import patch_footprint  # noqa: PLC0415

    return {"version": version, "files": len(files), "created_by_series": sorted(created),
            "absent_in_version": absent, "ungoogled_layer": {"applied": len(layer.applied), "failed": layer.failed},
            "pristine_differs": differ, "patches": own, "folders": by_folder(own),
            "footprint": patch_footprint.measure(PATCHES), "minutes": round((time.monotonic() - started) / 60, 1)}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("next")
    rehearsal = commands.add_parser("sparse")
    rehearsal.add_argument("--to", required=True)
    rehearsal.add_argument("--out", type=Path, required=True)
    rehearsal.add_argument("--verify", action="store_true")
    commands.add_parser("refresh").add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    if args.command == "next":
        print(json.dumps(next_versions(), indent=1))
        return 0
    if args.command == "refresh":
        log(f"refreshed: {refresh(args.out) or 'nothing changed'}")
        return 0
    report = sparse(args.to, args.out, args.verify)
    (args.out / f"rebase-{args.to}.json").write_text(json.dumps(report, indent=1), encoding="utf-8")
    log(json.dumps({k: report[k] for k in ("version", "files", "absent_in_version", "folders", "minutes")}))
    return 0 if all(p["applies"] for p in report["patches"]) else 1


if __name__ == "__main__":
    sys.exit(main())
