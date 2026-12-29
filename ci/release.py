"""One release of Luzarix Browser (`docs/development/ci.md`): the program as an installer and as archives, the engine when
the version brings another one, and `updates.json`. The workflow `release` calls the steps in this order; nobody sees
anything before the last one.

Usage: python ci/release.py plan [--version <x.y.z>] [--passed <file>] [--publish <branch> --publishing true]
       python ci/release.py prepare --version <x.y.z> [--passed <file>]
       python ci/release.py make --version <x.y.z> --program <folder> [--engine <folder> --passed <file>] --out <folder>
                                 [--rehearsal]
       python ci/release.py draft --version <x.y.z> --folder <folder> --commit <sha>
       python ci/release.py publish|look|drop --version <x.y.z>
`plan` looks whether the release can be made and settles its version (without `--version` the next patch version);
`prepare` writes the version and its section of `CHANGELOG.md`; `make` signs and looks at the files as an installed
program would; `draft` lays them on GitHub and compares; `publish` shows the draft to everybody, and `look` waits until
installed programs hear of it; `drop` deletes a draft.
`--passed`: the note of the checks of another engine (`engine/build/ci_release.py passed`); without it the engine stays.
Needs the GitHub CLI (`gh`) and `GH_TOKEN`, every step after `prepare` with write access to the repository's contents.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.request
from datetime import UTC, datetime
from pathlib import Path

import changelog
import program_files
import program_version
import release_files as files   # puts engine/build on the path, where the next three are
import ci_channel as channel
from ci_github import Release, gh, latest_tag, releases, updates, write_output
from common import read_json, sha256_file

VERSION = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
NOTES = "notes.md"
TRIES, PAUSE = 20, 15   # how often, and every how many seconds, is asked for what GitHub was just told


def number(version: str) -> tuple[int, ...]:
    found = VERSION.match(version)
    if not found:
        raise SystemExit(f"not a version of a release: {version}")
    return tuple(int(part) for part in found.groups())


def next_version(latest: str | None, own: str) -> str:
    """The version of the repository when it is not out yet, else the patch after the latest one."""
    if latest is None or number(own) > number(latest):
        return own
    major, minor, patch = number(latest)
    return f"{major}.{minor}.{patch + 1}"


def engine_line(passed: dict | None, engine: dict | None) -> str | None:
    """The Chromium version to tell people about: only when it is another one than before."""
    before = channel.newest(engine)
    return passed["version"] if passed and before and before["version"] != passed["version"] else None


def today() -> str:
    return datetime.now(UTC).strftime("%Y-%m-%d")


def section(version: str, passed: dict | None, engine: dict | None) -> str:
    """`CHANGELOG.md` with the section of the version."""
    text = changelog.FILE.read_text(encoding="utf-8")
    return changelog.released(text, version, today(), engine_line(passed, engine))


def current(repository: str) -> tuple[list[Release], dict | None]:
    """The releases, and `updates.json` of the latest one."""
    listed = releases(repository)
    return listed, updates(repository, latest_tag(repository, listed))


def expect_newer(version: str, latest: dict | None) -> None:
    if latest and number(version) <= number(latest["version"]):
        raise SystemExit(f"{version} is not newer than the latest release {latest['version']}")


def contains(commit: str) -> bool:
    """Whether the sources of this release hold those of the engine."""
    asked = ["git", "merge-base", "--is-ancestor", commit, "HEAD"]
    return subprocess.run(asked, cwd=changelog.REPO, check=False).returncode == 0


def plan(args: argparse.Namespace) -> None:
    listed, latest = current(args.repository)
    passed = read_json(args.passed) if args.passed else None
    version = args.version or next_version(latest and latest["version"], program_version.version())
    expect_newer(version, latest)
    if any(release.tag == channel.release_tag(version) and not release.draft for release in listed):
        raise SystemExit(f"{version} is out already")
    if passed and not contains(passed["commit"]):
        raise SystemExit(f"this branch does not have {passed['commit']}, which the engine was built from: merge it first")
    if passed is None and channel.newest(latest and latest["engine"]) is None:
        raise SystemExit("the first release needs an engine: name the run that checked it")
    if args.publish and args.publishing != "true":
        raise SystemExit("publishing is switched off (the variable LB_PUBLISH_RELEASES, docs/development/ci.md)")
    if args.publish and os.environ.get("GITHUB_REF_NAME") != args.publish:
        raise SystemExit(f"a release is made from the branch {args.publish}")
    entries = changelog.sections(section(version, passed, latest and latest["engine"]))[version]
    write_output("version", version)
    write_output("package_run", passed["package_run"] if passed else "")
    print(f"## Luzarix Browser {version}\n\n{changelog.markdown(entries)}\n")


def prepare(args: argparse.Namespace) -> None:
    _, latest = current(args.repository)
    passed = read_json(args.passed) if args.passed else None
    changelog.FILE.write_bytes(section(args.version, passed, latest and latest["engine"]).encode("utf-8"))
    if program_version.version() != args.version:
        program_version.write(args.version)
        program_version.lock()


def make(args: argparse.Namespace) -> None:
    keys = files.release_keys(args.rehearsal)
    listed, latest = current(args.repository)
    expect_newer(args.version, latest)
    base = channel.asset_base(args.repository, args.version)
    entries = changelog.sections(changelog.FILE.read_text(encoding="utf-8"))[args.version]
    args.out.mkdir(parents=True)
    for name in program_files.names(args.version):
        shutil.move(args.program / name, args.out / name)
    engine = files.kept_engines(latest and latest["engine"], listed, keys)
    if args.passed:
        engine = files.add_engine(engine, args.engine, read_json(args.passed), base, keys, args.out)
    if channel.newest(engine) is None:
        raise SystemExit("no engine is left to offer")
    program = files.program_part(args.out, args.version, base, changelog.plain(entries), keys.seed)
    files.write_updates(args.out, program, engine)
    if found := files.problems(args.out, args.version, base, keys, listed):
        raise SystemExit("nothing is released:\n" + "\n".join(found))
    text = changelog.release_text(entries, channel.newest(engine)["version"])
    (args.out.parent / NOTES).write_bytes(text.encode("utf-8"))
    print(text)


def draft_of(repository: str, tag: str) -> Release | None:
    return next((release for release in releases(repository) if release.tag == tag and release.draft), None)


def drop(args: argparse.Namespace) -> None:
    """Deletes the draft, never a release that is out."""
    tag = channel.release_tag(args.version)
    for _ in range(TRIES):
        if draft_of(args.repository, tag) is None:
            return
        gh("release", "delete", tag, "--repo", args.repository, "--yes", check=False)
        time.sleep(PAUSE)
    raise SystemExit(f"the draft of {tag} cannot be deleted")


def holds(release: Release | None, wanted: dict[str, Path]) -> bool:
    """Whether a release on GitHub has exactly these files, whole."""
    there = {asset.name: asset for asset in release.assets} if release else {}
    return there.keys() == wanted.keys() and all(
        (there[name].state, there[name].size) == ("uploaded", path.stat().st_size)
        and there[name].digest in ("", f"sha256:{sha256_file(path)}") for name, path in wanted.items())


def draft(args: argparse.Namespace) -> None:
    drop(args)
    tag, wanted = channel.release_tag(args.version), {path.name: path for path in sorted(args.folder.iterdir())}
    gh("release", "create", tag, *map(str, wanted.values()), "--repo", args.repository, "--draft", "--target", args.commit,
       "--title", f"Luzarix Browser {args.version}", "--notes-file", str(args.folder.parent / NOTES))
    if not holds(made := draft_of(args.repository, tag), wanted):
        raise SystemExit(f"the draft of {tag} does not hold the files that were made: {made}")
    print(f"the draft of {tag} holds {', '.join(wanted)}")


def publish(args: argparse.Namespace) -> None:
    gh("release", "edit", channel.release_tag(args.version), "--repo", args.repository, "--draft=false", "--latest")


def look(args: argparse.Namespace) -> None:
    address = channel.updates_url(args.repository)
    for _ in range(TRIES):
        if announced(address) == args.version:
            print(f"{args.version} is out: {address} announces it")
            return
        time.sleep(PAUSE)
    raise SystemExit(f"{args.version} is out, but {address} does not announce it")


def announced(address: str) -> str | None:
    """The version an installed program hears of now."""
    try:
        with urllib.request.urlopen(address, timeout=30) as answer:
            return json.load(answer)["version"]
    except (OSError, ValueError):
        return None


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    steps = {step.__name__: (step, commands.add_parser(step.__name__)) for step in
             (plan, prepare, make, draft, publish, look, drop)}
    for name, (_, step) in steps.items():
        step.add_argument("--repository", default=os.environ.get("GITHUB_REPOSITORY"))
        step.add_argument("--version", required=name != "plan")
        if name in ("plan", "prepare", "make"):
            step.add_argument("--passed", type=Path)
    steps["plan"][1].add_argument("--publish", help="publish it, from this branch only")
    steps["plan"][1].add_argument("--publishing", default="", help="the variable LB_PUBLISH_RELEASES")
    for name in ("program", "out"):
        steps["make"][1].add_argument(f"--{name}", type=Path, required=True)
    steps["make"][1].add_argument("--engine", type=Path)
    steps["make"][1].add_argument("--rehearsal", action="store_true", help="sign with a key of the moment")
    steps["draft"][1].add_argument("--folder", type=Path, required=True)
    steps["draft"][1].add_argument("--commit", required=True)
    args = parser.parse_args(argv)
    steps[args.command][0](args)
    return 0


if __name__ == "__main__":
    sys.exit(main())
