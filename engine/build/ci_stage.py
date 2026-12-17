"""One job of the CI build chain (plan §13.3). A GitHub-hosted job lives at most six hours and a Chromium build takes
about a day on four cores, so the build is a chain of jobs: each restores the state the one before packed (the tree
with its build output), prepares what is missing, builds until its time is spent, and packs the state again — or, when
ninja finishes, says `finished=true`. Exit code 0 is a finished or a paused build; anything else is a failure, and a
failure writes a verdict (`ci_verdict.py`) saying whether trying again can help.

The first job of a chain also builds the files of our own series and component first (`touched.py`): a compile error
of ours then shows after an hour instead of after a day. A restored state is checked (`ci_progress.py`): a restore that
makes ninja redo the earlier work stops the job at once.

Usage: python engine/build/ci_stage.py --root D:/lb --config official [--resume <volumes>] [--state-out <folder>]
                                       [--job-started <epoch seconds>] [--gate] [--hop <n>] [--budget-minutes <n>]
                                       [--verdict <file>]
Writes `finished` to $GITHUB_OUTPUT and the failed steps to the job's log and $GITHUB_STEP_SUMMARY.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

import ci_progress
import ci_state
from ci_report import summary
from ci_verdict import Verdict, verdict_for, write_verdict
from common import layout_for, log

BUILD = Path(__file__).resolve().parent
JOB_LIMIT_MINUTES = 355   # GitHub stops a job at 360
PACK_RESERVE_MINUTES = 45  # packing the state and uploading it
GATE_MINUTES = 150
GATE_CHUNK = 60            # targets per ninja command (the command line is limited)
MIN_FREE_GIB = 60
MIN_BUILD_MINUTES = 5
TIMEOUT_EXIT = 124
# One ninja job per logical processor (ninja's default is two more): a hosted runner has 16 GB of memory, and six heavy
# compiles at once took the runner down (run 49935938106: "lost communication with the server").
NINJA_JOBS = os.cpu_count() or 4


class JobFailed(Exception):
    """A stage of the job failed with `code`."""

    def __init__(self, stage: str, code: int = 1) -> None:
        super().__init__(f"{stage} failed with exit code {code}")
        self.stage = stage
        self.code = code or 1


def run_script(script: str, *arguments: str) -> int:
    """Runs one of the build scripts with this Python; returns its exit code."""
    return subprocess.run([sys.executable, str(BUILD / script), *arguments], check=False).returncode


def minutes_left(job_started: float, reserve: int = PACK_RESERVE_MINUTES) -> int:
    """Minutes ninja may use: what is left of the job after the time already spent and the reserve for packing."""
    spent = (time.time() - job_started) / 60
    return max(int(JOB_LIMIT_MINUTES - spent - reserve), 0)


def ninja_minutes(args: argparse.Namespace) -> int:
    """Minutes ninja may use from now on: what is left of the job, and no more than a rehearsal's budget."""
    minutes = minutes_left(args.job_started)
    return min(minutes, args.budget_minutes) if args.budget_minutes else minutes


def write_output(name: str, value: str) -> None:
    target = os.environ.get("GITHUB_OUTPUT")
    if target:
        with open(target, "a", encoding="utf-8") as stream:
            stream.write(f"{name}={value}\n")


def publish_summary(root: str, title: str) -> None:
    """The failed steps of every ninja log of this job: printed into the job's log (the API reads that, not the job
    summary) and added to the job summary. A log without failed steps is left out unless it is the only one."""
    logs = sorted(layout_for(root).state.glob("build-*.log"))
    failed = [path for path in logs if "FAILED:" in path.read_text(encoding="utf-8", errors="replace")]
    shown = failed or logs[-1:]
    text = "\n".join(summary(path, f"{title} ({path.name})") for path in shown)
    if text:
        print(text, flush=True)
    target = os.environ.get("GITHUB_STEP_SUMMARY")
    if target and text:
        with open(target, "a", encoding="utf-8") as stream:
            stream.write(text)


def free_gib(path: Path) -> float:
    return shutil.disk_usage(path.anchor or path).free / 2**30


def gate(root: str, config: str, minutes: int) -> int:
    """Builds the objects of the files our series touches, with `-k 0`, so every error of ours is seen at once. A
    failure of a chunk is not hidden by a later chunk that ran out of time."""
    from touched import gate_targets  # noqa: PLC0415  (needs the configured tree)

    targets, missing = gate_targets(root, config)
    log(f"compile gate: {len(targets)} objects" + (f", {len(missing)} sources without one" if missing else ""))
    started = time.time()
    failure = 0
    timed_out = False
    for first in range(0, len(targets), GATE_CHUNK):
        left = max(minutes - int((time.time() - started) / 60), 1)
        code = run_script("build.py", "--root", root, "--config", config, "--keep-going", "--time-budget", str(left),
                          "-j", str(NINJA_JOBS), *targets[first:first + GATE_CHUNK])
        if code == TIMEOUT_EXIT:
            timed_out = True
            break
        failure = failure or code
    return failure or (TIMEOUT_EXIT if timed_out else 0)


def build(root: str, config: str, minutes: int) -> int:
    """Runs ninja for `minutes` (0 would mean no limit to build.py: too little time left means a pause at once)."""
    if minutes < MIN_BUILD_MINUTES:
        log(f"only {minutes} minutes left in this job: packing the state without building")
        return TIMEOUT_EXIT
    return run_script("build.py", "--root", root, "--config", config, "--keep-going", "--time-budget", str(minutes),
                      "-j", str(NINJA_JOBS), "chrome")


def prepare(root: str, config: str, resume: Path | None) -> None:
    """Restores the earlier state (its volumes are deleted once unpacked: the disk is needed for the build), then
    fetches, applies and configures (each step skips what is done). Raises `JobFailed` naming the stage."""
    if resume is not None:
        ci_state.unpack(root, resume)
        shutil.rmtree(resume, ignore_errors=True)
    for stage, script, extra in (("fetch", "fetch.py", []), ("apply", "apply.py", []),
                                 ("configure", "configure.py", ["--config", config])):
        code = run_script(script, "--root", root, *extra)
        if code:
            raise JobFailed(stage, code)
    if resume is not None:
        verify_restore(root, config)


def verify_restore(root: str, config: str) -> None:
    """The restored build must still be a build in progress (see `ci_progress.py`)."""
    try:
        now, recorded = ci_progress.check(root, config)
    except ci_progress.StateInvalid as invalid:
        print(f"::error::{invalid}", flush=True)
        raise JobFailed("state") from invalid
    log(f"ninja has {now} steps to run after the restore" + (f" (packed with {recorded})" if recorded else ""))


def pack_state(args: argparse.Namespace) -> None:
    """Notes the steps still to run, then packs the state for the next job."""
    try:
        log(f"{ci_progress.record(args.root, args.config, args.hop)} steps still to run")
        ci_state.pack(args.root, args.state_out)
    except (subprocess.CalledProcessError, OSError) as problem:
        print(f"::error::the state could not be packed: {problem}", flush=True)
        raise JobFailed("pack") from problem


def run_job(args: argparse.Namespace) -> None:
    """The job; raises `JobFailed` on a failure. Writes `finished` for the workflow."""
    root = Path(args.root)
    root.mkdir(parents=True, exist_ok=True)
    log(f"free space on {root.anchor}: {free_gib(root):.0f} GiB")
    if free_gib(root) < MIN_FREE_GIB:
        raise SystemExit(f"less than {MIN_FREE_GIB} GiB free: a Chromium build does not fit")
    prepare(args.root, args.config, args.resume)
    if args.gate:
        code = gate(args.root, args.config, min(GATE_MINUTES, ninja_minutes(args)))
        if code not in (0, TIMEOUT_EXIT):
            publish_summary(args.root, "Our own files do not compile")
            raise JobFailed("gate", code)
    # Counted again after the gate: the gate's time is gone (2026-12-16 the first job built for the whole budget after
    # a gate and left no time to pack its state).
    code = build(args.root, args.config, ninja_minutes(args))
    if code not in (0, TIMEOUT_EXIT):
        publish_summary(args.root, f"The build failed (exit code {code})")
        raise JobFailed("build", code)
    write_output("finished", "true" if code == 0 else "false")
    if code == TIMEOUT_EXIT and args.state_out:
        pack_state(args)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", required=True)
    parser.add_argument("--config", default="official")
    parser.add_argument("--resume", type=Path, help="folder with the volumes of the earlier job's state")
    parser.add_argument("--state-out", type=Path, help="where to pack the state when the build is not finished")
    parser.add_argument("--job-started", type=float, default=time.time())
    parser.add_argument("--gate", action="store_true", help="build the files of our own code first")
    parser.add_argument("--hop", type=int, default=1, help="the number of this job in its chain")
    parser.add_argument("--budget-minutes", type=int, default=0, help="limit ninja to this many minutes (a rehearsal)")
    parser.add_argument("--verdict", type=Path, help="where to write the verdict of a failed job")
    args = parser.parse_args(argv)
    try:
        run_job(args)
    except JobFailed as failed:
        verdict: Verdict = verdict_for(failed.stage, failed.code, layout_for(args.root).state)
        log(f"verdict: {verdict.reason} ({'retry' if verdict.retry else 'no retry'})")
        if args.verdict:
            write_verdict(args.verdict, verdict)
        return failed.code
    return 0


if __name__ == "__main__":
    sys.exit(main())
