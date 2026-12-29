"""Whether Google has switched a feature for every Chrome since the engine was made (ADR 0019). It needs no new version
for that: the running Chromes of all people change within days, and an engine that stays as it was differs from each
of them. `chrome_launches.py` reads what is switched; this compares it with what the engine carries (`launches.h`) and,
when they differ, writes the lines and what to do as the text of an issue. The change has an id of its content, so that
it is told once.

Usage: python engine/build/launch_watch.py --out <file.md>      (writes `id` to $GITHUB_OUTPUT when something changed)
"""

from __future__ import annotations

import argparse
import sys
import tempfile
from pathlib import Path

import chrome_launches
from chrome_watch import write_output
from common import Pins, log
from drift_findings import Finding
from drift_layers import launched
from drift_tree import Tree

STEPS = """
Every Google Chrome of this version behaves so by now, and our profiles do not. To follow:

1. `python engine/build/chrome_launches.py --remote` writes the list the engine carries (`launches.h`); `python
   engine/build/drift_sources.py --out <folder> --record` keeps it with the version.
2. Does a value of the profile, or a patch of ours, have to agree with the feature (docs/development/ci.md, "What a new
   Chrome changes for a page")? Then change that too.
3. Commit, push, run `engine-build`. Another build of the same version is a repair: the profiles that ran on the version
   get it at their next start.
"""


def difference(ours: str, theirs: str) -> Finding | None:
    """What the header made now has and the engine's does not, or the other way round."""
    sides = [{"launches": chrome_launches.listed(header)} for header in (ours, theirs)]
    return next(iter(launched(*sides)), None)


def told(version: str, finding: Finding) -> str:
    lines = "\n".join(finding.lines)
    return f"Google switched features for every Chrome {version.split('.')[0]}:\n\n```diff\n{lines}\n```\n{STEPS}"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    version = Pins.read().chromium
    with tempfile.TemporaryDirectory() as folder:
        tree = Tree(version, Path(folder))
        theirs = chrome_launches.made_from(chrome_launches.current_seed(version), version,
                                           lambda path: tree.text(path) or "")
    finding = difference(chrome_launches.OUT.read_text(encoding="utf-8"), theirs)
    if finding is None:
        log("the engine carries what Google has switched")
        return 0
    args.out.write_text(told(version, finding), encoding="utf-8", newline="\n")
    log("\n".join(["Google has switched something since:", *finding.lines]))
    write_output(id=finding.id, chrome=version.split(".")[0])
    return 0


if __name__ == "__main__":
    sys.exit(main())
