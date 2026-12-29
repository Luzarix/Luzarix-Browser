"""Brings a commit into the default branch: the version and the changelog of a release, or an engine that was moved to
another Chromium on a branch of its own. When the default branch has gone on meanwhile, both are merged; when they do
not go together, an issue says so and somebody merges them by hand.

Usage: python ci/default_branch.py --branch <default branch> --title <what comes in> [--commit <sha>]
Run in a checkout with the whole history and the right to push. `--title` is the message of a merge. Exit code 1 when
the commit is not in the default branch afterwards.
"""

from __future__ import annotations

import argparse
import subprocess
import sys

TRIES = 3   # somebody may push between the merge and ours


def git(*arguments: str) -> bool:
    return subprocess.run(["git", *arguments], check=False).returncode == 0


def bring_in(commit: str, branch: str, title: str) -> bool:
    for _ in range(TRIES):
        if not git("fetch", "--quiet", "origin", branch) or not git("checkout", "--quiet", "--detach", f"origin/{branch}"):
            return False
        if not git("merge", "--quiet", "-m", title, commit):
            git("merge", "--abort")
            return False
        if git("push", "--quiet", "origin", f"HEAD:refs/heads/{branch}"):
            return True
    return False


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--branch", required=True)
    parser.add_argument("--title", required=True)
    parser.add_argument("--commit", default="HEAD")
    args = parser.parse_args()
    commit = subprocess.run(["git", "rev-parse", args.commit], check=True, capture_output=True, text=True).stdout.strip()
    if bring_in(commit, args.branch, args.title):
        print(f"{commit} is in {args.branch}")
        return 0
    subprocess.run(["gh", "issue", "create", "--title", f"{args.title}: to be merged by hand", "--body",
                    f"`{args.branch}` has changed in the same places: merge {commit} into it."], check=False)
    return 1


if __name__ == "__main__":
    sys.exit(main())
