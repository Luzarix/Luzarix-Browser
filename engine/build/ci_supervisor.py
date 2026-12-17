"""Keeps the engine build chain alive without anyone watching (plan §13.3). Each job of the chain starts the next, but a
job can die (the runner is cut, an upload fails, GitHub restarts a machine) before it does; then the chain's last state
artifact is the only trace of a day of work. This script, run every half hour and after every build run, finds such a
chain and starts its next job — unless the chain was stopped for a reason a repeat cannot cure (a compile error, a
patch that does not apply, a run cancelled by hand), or it has failed three times in a row.

Usage: python engine/build/ci_supervisor.py --repository <owner/name> [--dry-run]
Needs the GitHub CLI and `GH_TOKEN` with `actions: write` and `issues: write`.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from dataclasses import dataclass, replace
from pathlib import Path

from ci_verdict import Verdict, read_verdict
from common import log

WORKFLOW = "engine-build.yml"
STATE_ARTIFACT = "engine-state"
MAX_TRIES = 3
ACTIVE = {"queued", "in_progress", "waiting", "pending", "requested"}
FAILED = {"failure", "timed_out", "startup_failure"}


@dataclass(frozen=True)
class Run:
    id: int
    status: str
    conclusion: str
    created: str   # ISO 8601, compares as text
    built: bool = True  # its `stage` job ran (a nightly run that found nothing to build only plans)


@dataclass(frozen=True)
class State:
    run_id: int
    created: str


@dataclass(frozen=True)
class Decision:
    action: str      # wait | idle | stop | give_up | resume
    reason: str = ""
    run: int = 0     # the run whose state to resume


def decide(runs: list[Run], state: State | None, verdicts: dict[int, Verdict | None]) -> Decision:
    """What to do with the chain whose newest state is `state`; `verdicts` holds the verdict of each failed run."""
    if any(run.status in ACTIVE for run in runs):
        return Decision("wait", "a build run is active")
    if state is None:
        return Decision("idle", "no unfinished chain")
    later = [run for run in runs if run.created > state.created and run.id != state.run_id]
    if any(run.conclusion == "success" and run.built for run in later):
        return Decision("idle", "a later run succeeded: the chain finished")
    if any(run.conclusion == "cancelled" for run in later):
        return Decision("stop", "a run was cancelled: left as it is")
    failed = [run for run in later if run.conclusion in FAILED]
    for run in failed:
        verdict = verdicts.get(run.id)
        if verdict is not None and not verdict.retry:
            return Decision("stop", f"run {run.id}: {verdict.reason}")
    if len(failed) >= MAX_TRIES:
        return Decision("give_up", f"{len(failed)} tries from the state of run {state.run_id} failed")
    return Decision("resume", f"{len(failed)} failed tries so far", state.run_id)


def gh(*arguments: str, check: bool = True) -> str:
    done = subprocess.run(["gh", *arguments], capture_output=True, text=True, encoding="utf-8", check=check)
    return done.stdout


def list_runs(repository: str) -> list[Run]:
    listed = json.loads(gh("run", "list", "--repo", repository, "--workflow", WORKFLOW, "--limit", "60", "--json",
                           "databaseId,status,conclusion,createdAt") or "[]")
    return [Run(item["databaseId"], item["status"], item.get("conclusion") or "", item["createdAt"])
            for item in listed]


def stage_ran(repository: str, run_id: int) -> bool:
    """Whether the run built anything: its `stage` job ran. A nightly run that found nothing to build ends with
    success after its plan alone; it says nothing about a chain (2026-12-17 one such run made the supervisor take a
    chain whose job had died for finished)."""
    jobs = json.loads(gh("api", f"repos/{repository}/actions/runs/{run_id}/jobs") or "{}").get("jobs", [])
    return any(job["name"] == "stage" and job.get("conclusion") not in (None, "skipped") for job in jobs)


def with_stage_known(repository: str, runs: list[Run], state: State | None) -> list[Run]:
    """The runs, with `built` read for the successful ones later than the state (the only ones it matters for)."""
    if state is None:
        return runs
    return [replace(run, built=stage_ran(repository, run.id))
            if run.created > state.created and run.conclusion == "success" else run for run in runs]


def newest_state(repository: str) -> State | None:
    reply = json.loads(gh("api", f"repos/{repository}/actions/artifacts?name={STATE_ARTIFACT}&per_page=30"))
    live = [a for a in reply.get("artifacts", []) if not a["expired"]]
    live.sort(key=lambda a: a["created_at"], reverse=True)
    return State(live[0]["workflow_run"]["id"], live[0]["created_at"]) if live else None


def download_json(repository: str, run_id: int, artifact: str, file_name: str) -> dict | None:
    with tempfile.TemporaryDirectory() as folder:
        done = subprocess.run(["gh", "run", "download", str(run_id), "--repo", repository, "-n", artifact, "-D", folder],
                              capture_output=True, text=True, check=False)
        path = Path(folder) / file_name
        if done.returncode or not path.exists():
            return None
        return json.loads(path.read_text(encoding="utf-8"))


def verdicts_of(repository: str, runs: list[Run], state: State | None) -> dict[int, Verdict | None]:
    found: dict[int, Verdict | None] = {}
    for run in runs:
        if state and run.created > state.created and run.conclusion in FAILED:
            data = download_json(repository, run.id, "verdict", "verdict.json")
            found[run.id] = Verdict(**data) if data else None
    return found


def resume_arguments(chain: dict, run_id: int) -> list[str]:
    """The `gh workflow run` arguments that start the job after the one whose state is `run_id`'s."""
    fields = {"resume_run": str(run_id), "sha": chain.get("sha", ""), "gate": "false",
              "release": str(chain.get("release", True)).lower(),
              "merge_branch": str(chain.get("merge_branch", False)).lower(),
              "smoke": str(chain.get("smoke", False)).lower(), "hop": str(int(chain.get("hop", 1)) + 1)}
    arguments = ["workflow", "run", WORKFLOW, "--ref", chain.get("ref") or "main"]
    for name, value in fields.items():
        arguments += ["-f", f"{name}={value}"]
    return arguments


def report_give_up(repository: str, decision: Decision, state: State) -> None:
    title = f"Engine build chain stopped (state of run {state.run_id})"
    open_issues = gh("issue", "list", "--repo", repository, "--label", "engine-build", "--state", "open", "--json",
                     "title")
    if title in open_issues:
        return
    gh("label", "create", "engine-build", "--repo", repository, "--color", "B60205", "--force", check=False)
    gh("issue", "create", "--repo", repository, "--label", "engine-build", "--title", title, "--body",
       f"{decision.reason}. The state is kept for a few days: start the workflow engine-build with `resume_run` "
       f"{state.run_id} after the cause is removed.")


def supervise(repository: str, dry_run: bool) -> Decision:
    state = newest_state(repository)
    runs = with_stage_known(repository, list_runs(repository), state)
    decision = decide(runs, state, verdicts_of(repository, runs, state))
    log(f"{decision.action}: {decision.reason}")
    if decision.action == "give_up" and state and not dry_run:
        report_give_up(repository, decision, state)
    if decision.action == "resume" and not dry_run:
        chain = download_json(repository, decision.run, "chain", "chain.json") or {}
        gh(*resume_arguments(chain, decision.run), "--repo", repository)
        log(f"started the next job from the state of run {decision.run}")
    return decision


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repository", required=True)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)
    supervise(args.repository, args.dry_run)
    return 0


if __name__ == "__main__":
    sys.exit(main())
