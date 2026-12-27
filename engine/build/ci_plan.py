"""The first job of an engine build run decides whether the run goes on, and the last one writes the release notes.

`plan`: a run that continues a chain always goes on; a started one goes on unless an older engine build is still building
(two chains would only compete for the runners; one that only checks its package does not count) and then drops the
state of an unfinished chain; the nightly run builds a release, so it goes on only while releases are published and
what makes an engine (`ci_channel.inputs_hash`) differs from the newest one's.
`notes`: the release notes — the same hash and the checks table.

Usage: python engine/build/ci_plan.py plan --repository <owner/name> --run-id <id> --event <name> [--resume <run id>]
                                          [--publishing true]
       python engine/build/ci_plan.py notes --checks <summary.md> --out <file>
Writes `go` to $GITHUB_OUTPUT. Needs the GitHub CLI and `GH_TOKEN`.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

import ci_channel as channel
from ci_release import gh, release_tags
from common import ENGINE, Pins, log

RUNNING = {"queued", "in_progress", "waiting", "pending", "requested"}
WORKFLOW = "engine-build.yml"


def newest_release(tags: list[str]) -> str | None:
    engines = [tag for tag in tags if channel.TAG.match(tag)]
    return max(engines, key=channel.version_key, default=None)


def released_inputs(repository: str) -> str | None:
    """The inputs hash in the notes of the newest engine release (None when there is none)."""
    tag = newest_release(release_tags(repository))
    if tag is None:
        return None
    body = json.loads(gh("release", "view", tag, "--repo", repository, "--json", "body").stdout)["body"]
    return channel.inputs_in(body or "")


def still_building(repository: str, run_id: int) -> bool:
    """Whether a running engine build still builds: any job besides its release (the checks of a finished package)
    is not done. A run whose package is only being checked has packed its build cache and needs no runner of ours, so
    the next build may start beside it (owner 2026-12-18: no idle pipeline)."""
    jobs = json.loads(gh("run", "view", str(run_id), "--repo", repository, "--json", "jobs").stdout or "{}").get("jobs")
    if not jobs:
        return True
    return any(job["status"] != "completed" and not job["name"].startswith("release") for job in jobs)


def other_runs_active(repository: str, run_id: int) -> bool:
    """Whether an older engine build is still building. Of two runs started together the older goes on, so that they
    do not both see the other and both stop."""
    listed = gh("run", "list", "--repo", repository, "--workflow", WORKFLOW, "--limit", "30", "--json",
                "databaseId,status")
    older = [run["databaseId"] for run in json.loads(listed.stdout or "[]")
             if run["status"] in RUNNING and run["databaseId"] < run_id]
    return any(still_building(repository, identifier) for identifier in older)


def drop_stale_states(repository: str) -> int:
    """Deletes the state artifacts of an unfinished chain: a build started from scratch replaces it (two chains would
    mix their states, and the supervisor would go on with the old one)."""
    reply = json.loads(gh("api", f"repos/{repository}/actions/artifacts?name=engine-state&per_page=100").stdout or "{}")
    stale = [item["id"] for item in reply.get("artifacts", []) if not item.get("expired")]
    for identifier in stale:
        gh("api", "-X", "DELETE", f"repos/{repository}/actions/artifacts/{identifier}", check=False)
    return len(stale)


def decide(event: str, resume: str, busy: bool, inputs: str, released: str | None,
           publishing: bool) -> tuple[bool, str]:
    """Whether the run goes on, and why."""
    if resume:
        return True, f"continues the chain of run {resume}"
    if busy:
        return False, "another engine build is running"
    if event == "schedule" and not publishing:
        return False, "releases are held back: there is nothing to build at night"
    if event == "schedule" and inputs == released:
        return False, "the newest release was built from the same engine inputs"
    return True, "a new build"


def notes_text(inputs: str, checks: str, version: str) -> str:
    return (f"Luzarix Browser engine, Chromium {version}.\n\nBuilt from the open sources of this repository by GitHub "
            f"Actions; the signed manifest names every file and its SHA-256.\n\n{channel.INPUTS_LABEL} {inputs}\n\n"
            f"{checks}")


def write_output(name: str, value: str) -> None:
    target = os.environ.get("GITHUB_OUTPUT")
    if target:
        with open(target, "a", encoding="utf-8") as stream:
            stream.write(f"{name}={value}\n")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    plan = commands.add_parser("plan")
    plan.add_argument("--repository", required=True)
    plan.add_argument("--run-id", type=int, required=True)
    plan.add_argument("--event", required=True)
    plan.add_argument("--resume", default="")
    plan.add_argument("--publishing", default="", help="the variable LB_PUBLISH_RELEASES: anything but `true` is no")
    notes = commands.add_parser("notes")
    notes.add_argument("--checks", type=Path, required=True)
    notes.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    inputs = channel.inputs_hash(ENGINE)
    if args.command == "notes":
        checks = args.checks.read_text(encoding="utf-8") if args.checks.exists() else ""
        args.out.write_text(notes_text(inputs, checks, Pins.read().chromium), encoding="utf-8", newline="\n")
        return 0
    go, why = decide(args.event, args.resume, bool(not args.resume and other_runs_active(args.repository, args.run_id)),
                     inputs, released_inputs(args.repository) if args.event == "schedule" else None,
                     args.publishing == "true")
    log(f"{'going on' if go else 'stopping'}: {why}")
    if go and not args.resume:
        log(f"{drop_stale_states(args.repository)} states of an earlier chain dropped")
    write_output("go", str(go).lower())
    return 0


if __name__ == "__main__":
    sys.exit(main())
