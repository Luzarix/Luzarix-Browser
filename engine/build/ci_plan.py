"""The first job of an engine build run decides whether the run goes on.

A run that continues a chain always goes on; a started one goes on unless an older engine build is still building
(two chains would only compete for the runners; one that only checks its package does not count) and then drops the
state of an unfinished chain; the nightly run builds a release, so it goes on only while releases are published and
what makes an engine (`ci_channel.inputs_hash`) differs from what the newest released one was made of (`source` in
`updates.json`).

Usage: python engine/build/ci_plan.py --repository <owner/name> --run-id <id> --event <name> [--resume <run id>]
                                      [--publishing true]
Writes `go` to $GITHUB_OUTPUT. Needs the GitHub CLI and `GH_TOKEN`.
"""

from __future__ import annotations

import argparse
import json
import sys

import ci_channel as channel
from ci_github import gh, latest_tag, releases, updates, write_output
from common import ENGINE, log

RUNNING = {"queued", "in_progress", "waiting", "pending", "requested"}
WORKFLOW = "engine-build.yml"


def released_inputs(repository: str) -> str | None:
    """The inputs hash of the newest released engine (None when there is none)."""
    listed = updates(repository, latest_tag(repository, releases(repository)))
    return ((listed or {}).get("engine", {}).get("source") or {}).get("inputs")


def still_building(repository: str, run_id: int) -> bool:
    """Whether a running engine build still builds: any job besides `check` (the checks of a finished package) is not
    done. A run whose package is only being checked has packed its build cache and needs no runner of ours, so the next
    build may start beside it."""
    jobs = json.loads(gh("run", "view", str(run_id), "--repo", repository, "--json", "jobs").stdout or "{}").get("jobs")
    if not jobs:
        return True
    return any(job["status"] != "completed" and not job["name"].startswith("check") for job in jobs)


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


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repository", required=True)
    parser.add_argument("--run-id", type=int, required=True)
    parser.add_argument("--event", required=True)
    parser.add_argument("--resume", default="")
    parser.add_argument("--publishing", default="", help="the variable LB_PUBLISH_RELEASES: anything but `true` is no")
    args = parser.parse_args(argv)
    inputs, publishing = channel.inputs_hash(ENGINE), args.publishing == "true"
    go, why = decide(args.event, args.resume, bool(not args.resume and other_runs_active(args.repository, args.run_id)),
                     inputs, released_inputs(args.repository) if args.event == "schedule" and publishing else None,
                     publishing)
    log(f"{'going on' if go else 'stopping'}: {why}")
    if go and not args.resume:
        log(f"{drop_stale_states(args.repository)} states of an earlier chain dropped")
    write_output("go", str(go).lower())
    return 0


if __name__ == "__main__":
    sys.exit(main())
