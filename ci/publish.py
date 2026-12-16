"""Puts the repository on GitHub as a public one (WU-C-01, WU-0-10): a filtered copy of the history (paths of the
developer's computer and links to internal documents in old commits are rewritten), checked with `scan_public.py
--history`, then pushed with the GitHub CLI into the empty repository (or a new one). Afterwards the working repository
follows the public one: the files are the same, only the history of old commits is the rewritten one.

Usage: python ci/publish.py --repository <owner/name> [--description <text>] [--dry-run]
Needs a token for the GitHub CLI (`GH_TOKEN`, see `ci/with-env.ps1`) and `git filter-repo` (`pip install
git-filter-repo`). `--dry-run` stops after the scan and prints where the filtered copy is.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
# Pushes answered by the GitHub CLI's token, not by a credential manager that might ask in a window.
CREDENTIALS = ("-c", "credential.helper=", "-c", "credential.helper=!gh auth git-credential")
DESCRIPTION = "Anti-detect browser: a Chromium fork with engine-level fingerprint emulation, a local API and a CLI."
# `git filter-repo --replace-text` rules (regular expressions over file contents), most specific first.
RULES = r"""regex:[A-Za-z]:[\\/]Luzarix[D]ev[\\/][^\s`"')]*==>a local folder
regex:[A-Za-z]:[\\/]Projects[\\/][^`"'\n]*==>an internal document
regex:\.\.\./browser-[p]rogress[^\s`]*==>an internal document
regex:07\.11\.2025==>internal
regex:browser-[p]rogress==>progress notes
regex:LUZARIX_BROWSER_[P]LAN==>the plan
regex:Workflow Builder \(Luzarix\)==>Workflow Builder
regex:Luzarix[D]ev==>BuildDisk
"""


def run(*command: str, cwd: Path | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(command, cwd=cwd, check=True, text=True, encoding="utf-8", errors="replace")


def apply_rules(text: str, rules: str = RULES) -> str:
    """What `git filter-repo` makes of a text with these rules (the tests check the rules with it)."""
    for line in rules.splitlines():
        pattern, _, replacement = line.removeprefix("regex:").partition("==>")
        text = re.sub(pattern, replacement, text)
    return text


def filtered_copy(destination: Path) -> Path:
    """A clone of the committed history with the rules applied."""
    if subprocess.run(["git", "status", "--porcelain"], cwd=REPO, capture_output=True, text=True,
                      check=True).stdout.strip():
        raise SystemExit("commit or stash the changes first: only committed history is published")
    clone = destination / "public"
    # M: (FAT32) records no owner, so git calls the repository "dubious"; this one command trusts it.
    run("git", "-c", f"safe.directory={REPO.as_posix()}/.git", "clone", "--no-hardlinks", "--quiet", str(REPO), str(clone))
    rules = destination / "rules.txt"
    rules.write_text(RULES, encoding="utf-8", newline="\n")
    run("git", "filter-repo", "--force", "--replace-text", str(rules), cwd=clone)
    return clone


def scan(clone: Path) -> None:
    result = subprocess.run([sys.executable, str(clone / "ci" / "scan_public.py"), "--history"], cwd=clone,
                            check=False)
    if result.returncode:
        raise SystemExit("the filtered copy is not clean: add rules to RULES in ci/publish.py")


def exists(repository: str) -> bool:
    return subprocess.run(["gh", "repo", "view", repository], capture_output=True, check=False).returncode == 0


def upload(clone: Path, repository: str, description: str) -> None:
    """Pushes the filtered copy: into the empty repository its owner made (a token limited to one repository cannot
    create repositories), or into a new public one when the login allows it."""
    if not exists(repository):
        run("gh", "repo", "create", repository, "--public", "--description", description, "--source", str(clone),
            "--remote", "origin", "--push")
        return
    run("git", "remote", "add", "origin", f"https://github.com/{repository}.git", cwd=clone)
    run("git", *CREDENTIALS, "push", "--set-upstream", "origin", "HEAD", cwd=clone)


def adopt(repository: str) -> None:
    """Makes the working repository follow the public one, when both hold the same files."""
    url = f"https://github.com/{repository}.git"
    remotes = subprocess.run(["git", "remote"], cwd=REPO, capture_output=True, text=True, check=True).stdout.split()
    run("git", "remote", "set-url" if "origin" in remotes else "add", "origin", url, cwd=REPO)
    # The token of the GitHub CLI answers for pushes from here on (`ci/with-env.ps1` puts it into the environment).
    run("git", "config", "--local", "--replace-all", "credential.helper", "", cwd=REPO)
    run("git", "config", "--local", "--add", "credential.helper", "!gh auth git-credential", cwd=REPO)
    run("git", "fetch", "--quiet", "origin", cwd=REPO)
    branch = subprocess.run(["git", "branch", "--show-current"], cwd=REPO, capture_output=True, text=True,
                            check=True).stdout.strip()
    if subprocess.run(["git", "diff", "--quiet", "HEAD", f"origin/{branch}"], cwd=REPO, check=False).returncode:
        print("the public repository differs from the working one: not switching the history")
        return
    run("git", "reset", "--hard", "--quiet", f"origin/{branch}", cwd=REPO)
    run("git", "branch", "--set-upstream-to", f"origin/{branch}", cwd=REPO)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repository", required=True, help="owner/name of the repository to create")
    parser.add_argument("--description", default=DESCRIPTION)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)
    with tempfile.TemporaryDirectory(prefix="lb-public-") as folder:
        clone = filtered_copy(Path(folder))
        scan(clone)
        if args.dry_run:
            print(f"clean: {clone} (deleted when this command ends)")
            return 0
        upload(clone, args.repository, args.description)
    adopt(args.repository)
    print(f"published: https://github.com/{args.repository}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
