"""Scans the repository for what must not go public: paths of a developer's computer, links to internal
documents, personal e-mail addresses, key material and tokens. Tracked text files by default; `--history` also scans
every line ever added, the messages and the authors of the commits.

Names of one's own that must stay private stand in a file outside the repository, a regular expression a line, which
the variable `LB_PRIVATE_WORDS` names.

Usage: python ci/scan_public.py [--history]   (exit code 1 when something is found)
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
RULES: dict[str, re.Pattern[str]] = {
    "machine path": re.compile(r"(?i)(?<![A-Za-z0-9])[DGHM]:[\\/]|[A-Z]:[\\/]Users[\\/](?!me[\\/])"),
    "e-mail address": re.compile(r"[\w.+-]+@[A-Za-z][\w-]*(?:\.[\w-]+)*\.[A-Za-z]{2,}"),
    "private key": re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
    "token": re.compile(r"\b(?:ghp_|github_pat_|AKIA|xox[bap]-)[A-Za-z0-9_]{16,}"),
}
ALLOWED_ADDRESSES = re.compile(r"@(?:example\.(?:com|org)|[\w.-]*\.invalid|users\.noreply\.github\.com|noreply\.\w+\.\w+)$|"
                               r"^noreply@|^git@github\.com$|^gcm@chrome\.com$")   # the last: a constant of Chromium's push client
# Folders of a GitHub-hosted runner, named by the workflows and their documents: not a developer's computer. The
# backslash may be doubled (Python source: `D:\\pagefile.sys`, the page file `ci_pagefile.py` adds on a runner).
RUNNER_PATHS = re.compile(r"D:[\\/]+(?:lb(?:-[\w-]+)?|tmp|cargo-target|pagefile\.sys)(?![\w-])|C:[\\/]Users[\\/]runneradmin")
SKIPPED = {"ci/tests/test_scan_public.py"}   # its samples are what the scan looks for
BINARY_SUFFIXES = {".png", ".jpg", ".ico", ".bin", ".zip", ".7z", ".gz", ".woff2", ".wasm", ".exe", ".dll", ".pdb"}


def private_words() -> dict[str, re.Pattern[str]]:
    """The rule of the names listed in the file `LB_PRIVATE_WORDS`; none without the variable."""
    listed = os.environ.get("LB_PRIVATE_WORDS")
    words = [word for word in Path(listed).read_text(encoding="utf-8").splitlines() if word.strip()] if listed else []
    return {"private name": re.compile("|".join(words))} if words else {}


def scan_line(line: str) -> list[str]:
    """The names of the rules a line breaks."""
    found = []
    line = RUNNER_PATHS.sub("", line)
    for name, rule in RULES.items():
        for match in rule.finditer(line):
            if name == "e-mail address" and ALLOWED_ADDRESSES.search(match[0]):
                continue
            found.append(name)
            break
    return found


def scan_text(path: str, text: str) -> list[str]:
    return [f"{path}:{number}: {name}: {line.strip()[:120]}" for number, line in enumerate(text.splitlines(), 1)
            for name in scan_line(line)]


def git(*arguments: str) -> str:
    return subprocess.run(["git", *arguments], cwd=REPO, capture_output=True, text=True, encoding="utf-8",
                          errors="replace", check=True).stdout


def tracked_files() -> list[str]:
    return [name for name in git("ls-files").splitlines()
            if name not in SKIPPED and Path(name).suffix.lower() not in BINARY_SUFFIXES]


def scan_tree() -> list[str]:
    problems = []
    for name in tracked_files():
        problems += scan_text(name, (REPO / name).read_text(encoding="utf-8", errors="replace"))
    return problems


def scan_history() -> list[str]:
    """Every line added in any commit, with the file it was added to; the messages; the names and addresses of the
    authors."""
    problems, current = [], ""
    for line in git("log", "--all", "-p", "--no-color", "--format=commit %H").splitlines():
        if line.startswith("+++ b/"):
            current = line[6:]
        elif line.startswith("+") and not line.startswith("+++") and current not in SKIPPED:
            problems += [f"history {current}: {name}: {line[1:].strip()[:100]}" for name in scan_line(line[1:])]
    for message in git("log", "--all", "--format=%h %B%x00").split("\0"):
        commit = message.strip()[:7]
        problems += [f"history message {commit}: {name}: {line.strip()[:100]}" for line in message.splitlines()
                     for name in scan_line(line)]
    for person in sorted(set(git("log", "--all", "--format=%an <%ae>%n%cn <%ce>").splitlines())):
        if not ALLOWED_ADDRESSES.search(person.rstrip(">")):
            problems.append(f"history author: {person}")
    return sorted(set(problems))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--history", action="store_true")
    args = parser.parse_args(argv)
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")   # findings quote text with any character
    RULES.update(private_words())
    problems = scan_tree() + (scan_history() if args.history else [])
    print("\n".join(problems))
    print(f"public scan: {len(tracked_files())} files{' and history' if args.history else ''}, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
