"""What a failed job of the build chain says about itself: whether trying again can help. A compile error of ours, a
patch that does not apply or a restore that lost the earlier work gives the same result every time and needs a fix; a
download that broke, a runner that was cut, an upload that failed does not. The supervisor (`ci_supervisor.py`) starts
the next try only for the second kind, and only a few times.

The verdict is a small JSON file the job uploads as the artifact `verdict`.
"""

from __future__ import annotations

import json
from dataclasses import asdict, dataclass
from pathlib import Path

# Stages of a job, in order. A failure in one of these repeats unchanged.
PERMANENT_STAGES = {"apply", "state"}
# These repeat unchanged only when ninja printed a failed step (a compile or link error).
BUILD_STAGES = {"gate", "build"}


@dataclass(frozen=True)
class Verdict:
    stage: str
    exit_code: int
    retry: bool
    reason: str


def has_failed_steps(state_dir: Path) -> bool:
    """Whether any ninja log of the job holds a step that failed (ninja prints `FAILED:` before its command)."""
    return any("FAILED:" in log.read_text(encoding="utf-8", errors="replace") for log in state_dir.glob("build-*.log"))


def verdict_for(stage: str, exit_code: int, state_dir: Path) -> Verdict:
    if stage in PERMANENT_STAGES:
        reason = {"apply": "a patch does not apply to these sources", "state": "the restored state is not usable"}[stage]
        return Verdict(stage, exit_code, False, reason)
    if stage in BUILD_STAGES and has_failed_steps(state_dir):
        return Verdict(stage, exit_code, False, "the compiler or the linker rejected our code: a fix is needed")
    return Verdict(stage, exit_code, True, f"the {stage} stage failed without a compile error: a repeat may pass")


def write_verdict(path: Path, verdict: Verdict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(asdict(verdict), indent=1) + "\n", encoding="utf-8", newline="\n")


def read_verdict(path: Path) -> Verdict | None:
    try:
        return Verdict(**json.loads(path.read_text(encoding="utf-8")))
    except (OSError, ValueError, TypeError):
        return None
