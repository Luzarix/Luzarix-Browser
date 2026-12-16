"""What a failed CI build says, short enough for a job summary: the compile steps that failed with the lines that name the
error (ninja prints a `FAILED:` line, the compiler's command and then its messages), and the last progress line."""

from __future__ import annotations

import re
from pathlib import Path

PROGRESS = re.compile(r"^\[(\d+)/(\d+)\]")
ERROR_LINE = re.compile(r"(error|fatal error|undefined symbol|LNK\d+)\b", re.IGNORECASE)


def failures_in(text: str, limit: int = 12, lines_each: int = 8) -> list[str]:
    """The first `limit` failed steps: the target of each and up to `lines_each` of its error lines."""
    failures: list[list[str]] = []
    current: list[str] | None = None
    for line in text.splitlines():
        if line.startswith("FAILED:"):
            if len(failures) >= limit:
                break
            current = [line.strip()]
            failures.append(current)
        elif current is not None:
            if PROGRESS.match(line) or line.startswith("ninja:"):
                current = None
            elif ERROR_LINE.search(line) and len(current) <= lines_each:
                current.append(line.strip()[:300])
    return ["\n".join(entry) for entry in failures]


def progress_in(text: str) -> tuple[int, int] | None:
    """The last `[done/total]` of the log."""
    found = None
    for line in text.splitlines():
        match = PROGRESS.match(line)
        if match:
            found = (int(match[1]), int(match[2]))
    return found


def summary(log: Path, title: str) -> str:
    """Markdown for `$GITHUB_STEP_SUMMARY`."""
    text = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
    steps = progress_in(text)
    lines = [f"### {title}", ""]
    lines.append(f"Progress: {steps[0]} of {steps[1]} steps" if steps else "No ninja progress in the log.")
    failed = failures_in(text)
    if failed:
        lines += ["", f"**{len(failed)} failed step(s)** (first ones):", ""]
        lines += [f"```\n{entry}\n```" for entry in failed]
    return "\n".join(lines) + "\n"
