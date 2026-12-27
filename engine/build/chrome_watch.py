"""Watches for a new stable Chrome and moves the engine onto it (plan §13.6): when the newest stable Chrome that most
people have (`rebase.widespread`) has an ungoogled-chromium tag (and one in ungoogled-chromium-windows) newer than the
pinned version, the pins are changed, the Luzarix series is carried over (`rebase.py sparse`, then `refresh`: exact
diffs), and the work folder holds the result for a commit. A patch that does not carry over is a conflict: the pins
stay moved (the branch carries them) and a report is written for whoever resolves it. The features Google launched for
the new version are read anew, and what the new Chromium changes for a page is written down with a place for the
answers (`drift_sources.py`, ADR 0019): the build starts, but nothing is released while one is missing.

Usage: python engine/build/chrome_watch.py check
       python engine/build/chrome_watch.py move --work <folder>      (LB_ENGINE_ROOT names the engine work root)
Both print one JSON line and write `move`, `version`, `branch` to $GITHUB_OUTPUT (`move` also `conflicts` and `findings`,
how many need an answer: `<work>/fingerprint/sources.md`); `move` exits with 3 on conflicts.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import chrome_launches
import drift_sources
import rebase
from common import ENGINE, UNGOOGLED_URL, UNGOOGLED_WINDOWS_URL, Pins, layout_for, log
from fetch import fetch_repo

CONFLICTS = 3
TAG = re.compile(r"^(?P<version>\d+(?:\.\d+){3})-(?P<revision>\d+)$")


def version_tuple(version: str) -> tuple[int, ...]:
    return tuple(int(part) for part in re.split(r"[.-]", version))


def parse_tags(listing: str) -> dict[str, str]:
    """Tag name to commit from `git ls-remote --tags`; an annotated tag's own entry gives way to its peeled commit."""
    tags: dict[str, str] = {}
    for line in listing.splitlines():
        commit, _, ref = line.partition("\t")
        name = ref.removeprefix("refs/tags/")
        if name.endswith("^{}") or name not in tags:
            tags[name.removesuffix("^{}")] = commit
    return {name: commit for name, commit in tags.items() if TAG.match(name)}


def choose(stable: str, current: str, ungoogled: dict[str, str], windows: dict[str, str]) -> dict:
    """The move to make: the newest revision of `stable` that both repositories tag, or why there is none."""
    if version_tuple(stable) <= version_tuple(current):
        return {"move": False, "reason": f"Chrome {stable} is not newer than the engine's {current}"}
    both = [tag for tag in ungoogled if tag in windows and TAG.match(tag)["version"] == stable]
    if not both:
        return {"move": False, "reason": f"Chrome {stable} is out, but ungoogled-chromium has no tag for it yet",
                "stable": stable}
    tag = max(both, key=version_tuple)
    return {"move": True, "version": stable, "tag": tag, "ungoogled": ungoogled[tag], "ungoogled_windows": windows[tag]}


def remote_tags(url: str) -> dict[str, str]:
    return parse_tags(subprocess.run(["git", "ls-remote", "--tags", url], capture_output=True, text=True,
                                     check=True).stdout)


def branch_name(version: str) -> str:
    return f"engine/chromium-{version}"


def branch_exists(version: str) -> bool:
    found = subprocess.run(["git", "ls-remote", "--heads", "origin", branch_name(version)], capture_output=True,
                           text=True, check=False)
    return bool(found.stdout.strip())


def conflict_report(report: dict) -> str:
    """Markdown for the issue: per patch that does not carry over, the hunks and what `patch` said."""
    lines = [f"Chromium {report['version']}: the series does not carry over.", ""]
    for patch in report["patches"]:
        if patch["applies"] and not patch["failed"]:
            continue
        lines += [f"### {patch['patch']}", f"{patch['failed']} failed hunk(s) of {patch['hunks']}, "
                  f"{patch['missing_files']} missing file(s).", "", "```", patch["output"].strip()[-1200:], "```", ""]
    lines += ["Folders: " + json.dumps(report["folders"]), "",
              f"The branch `{branch_name(report['version'])}` carries the new pins. The base the patches were tried on",
              "is in the workflow's artifact `rebase`: resolve each conflict against it (`engine/build/rebase.py`,",
              "`docs/ci.md`), push the patches to the branch, and run the workflow `engine-build` on the branch with",
              "`release` and `merge_branch` on."]
    return "\n".join(lines) + "\n"


def write_output(**values: str) -> None:
    target = os.environ.get("GITHUB_OUTPUT")
    if target:
        with open(target, "a", encoding="utf-8") as stream:
            stream.writelines(f"{name}={value}\n" for name, value in values.items())


def decide() -> dict:
    decision = choose(rebase.stable_chrome(), Pins.read().chromium, remote_tags(UNGOOGLED_URL),
                      remote_tags(UNGOOGLED_WINDOWS_URL))
    if decision["move"] and branch_exists(decision["version"]):
        decision = {"move": False, "reason": f"{branch_name(decision['version'])} exists: the move is under way"}
    return decision


def set_pins(decision: dict) -> None:
    for name, value in (("CHROMIUM_VERSION", decision["version"]), ("UNGOOGLED_COMMIT", decision["ungoogled"]),
                        ("UNGOOGLED_WINDOWS_COMMIT", decision["ungoogled_windows"])):
        (ENGINE / name).write_text(value + "\n", encoding="utf-8", newline="\n")


def compare(work: Path) -> int:
    """Records what the new Chromium changes for a page; returns how many findings wait for an answer."""
    chrome_launches.main(["--remote"])
    drift_sources.main(["--out", str(work / "fingerprint"), "--record"])
    return len(json.loads((work / "fingerprint" / "sources.json").read_text(encoding="utf-8"))["open"])


def move(work: Path) -> int:
    decision = decide()
    print(json.dumps(decision))
    write_output(move=str(decision["move"]).lower(), version=decision.get("version", ""),
                 branch=branch_name(decision["version"]) if decision["move"] else "")
    if not decision["move"]:
        return 0
    set_pins(decision)
    layout = layout_for(None)
    fetch_repo(layout.ungoogled, UNGOOGLED_URL, decision["ungoogled"])
    fetch_repo(layout.ungoogled_windows, UNGOOGLED_WINDOWS_URL, decision["ungoogled_windows"])
    report = rebase.sparse(decision["version"], work, False)
    (work / "report.json").write_text(json.dumps(report, indent=1), encoding="utf-8")
    write_output(findings=str(compare(work)))
    if all(patch["applies"] and not patch["failed"] for patch in report["patches"]):
        log(f"refreshed: {rebase.refresh(work) or 'nothing changed'}")
        return 0
    (work / "conflicts.md").write_text(conflict_report(report), encoding="utf-8")
    write_output(conflicts="true")
    return CONFLICTS


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("check")
    commands.add_parser("move").add_argument("--work", type=Path, required=True)
    args = parser.parse_args(argv)
    if args.command == "check":
        decision = decide()
        print(json.dumps(decision))
        write_output(move=str(decision["move"]).lower(), version=decision.get("version", ""))
        return 0
    return move(args.work)


if __name__ == "__main__":
    sys.exit(main())
