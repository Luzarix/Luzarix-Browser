"""The real names of sites in the words of the browser that a page, a server, an extension or the person meets.

ungoogled-chromium writes the addresses of Google, YouTube and others in the sources in a masked form (`goo.gl` becomes
`goo.gl.` + `qjz9zk`), so that no forgotten service reaches them. The mask also stands in the messages of errors, in
reports, in the data a passkey signs and in the links of the browser's own pages: `new Audio(...).play()` alone tells a
page that this is not Chrome. The files of `engine/patches/site-names.list` get their real names back after the Luzarix
series; every other file keeps the mask, the browser's own services above all.

The way back is made from ungoogled-chromium's own list of rules. A file whose names, masked again, are not exactly the
file as it was stops the build.
"""

from __future__ import annotations

import fnmatch
import re
from pathlib import Path

from common import ENGINE, Layout

LIST = ENGINE / "patches" / "site-names.list"
MASK = "qjz9zk"
GROUP = re.compile(r"\\g<(\d+)>")


def pieces(pattern: str) -> tuple[str, list[str]]:
    """What a rule's pattern matches, written as a replacement, and the groups it refers to (conditions around the
    name are left out)."""
    name, groups, at = "", [], 0
    while at < len(pattern):
        if pattern[at] == "(":
            end = pattern.index(")", at) + 1
            if not pattern.startswith("(?", at):
                groups.append(pattern[at:end])
                name += rf"\g<{len(groups)}>"
            at = end
        elif pattern[at] == "\\":
            name += pattern[at + 1]
            at += 2
        else:
            name += pattern[at]
            at += 1
    return name, groups


class SiteNames:
    """The files whose names are restored, and the rules in both directions."""

    def __init__(self, rules: list[str], files: set[str]):
        self.files = files
        self.masking = [(re.compile(pattern), masked) for pattern, masked in (rule.split("#") for rule in rules)]
        self.restoring = [self.way_back(*rule.split("#")) for rule in rules]

    @staticmethod
    def way_back(pattern: str, masked: str) -> tuple[re.Pattern, str]:
        name, groups = pieces(pattern)
        parts = GROUP.split(masked)
        return re.compile("".join(groups[int(part) - 1] if odd else re.escape(part)
                                  for part, odd in zip(parts, [False, True] * len(parts)))), name

    @staticmethod
    def through(rules: list[tuple[re.Pattern, str]], text: str) -> str:
        for pattern, replacement in rules:
            text = pattern.sub(replacement, text)
        return text

    def restored(self, rel: str, content: bytes) -> bytes:
        """The file with its real names. Latin-1 keeps every byte of a file in any encoding."""
        before = content.decode("latin-1")
        after = self.through(self.restoring, before)
        if MASK in after or self.through(self.masking, after) != before:
            raise SystemExit(f"{rel}: the way back from the masked names is not exact")
        return after.encode("latin-1")


def chosen(patterns: list[str], masked_files: list[str]) -> set[str]:
    """The masked files the list names, by path or with `*`. A line that names none is out of date."""
    files: set[str] = set()
    for pattern in patterns:
        found = fnmatch.filter(masked_files, pattern) if "*" in pattern else [f for f in masked_files if f == pattern]
        if not found:
            raise SystemExit(f"site-names.list: {pattern} is not among the files ungoogled-chromium masks")
        files.update(found)
    return files


def lines_of(path: Path) -> list[str]:
    lines = (line.split("#", 1)[0].strip() for line in path.read_text(encoding="utf-8").splitlines())
    return [line for line in lines if line]


def site_names(layout: Layout, listed: Path = LIST) -> SiteNames:
    rules = [r for r in (layout.ungoogled / "domain_regex.list").read_text(encoding="utf-8").splitlines() if r]
    masked = (layout.ungoogled / "domain_substitution.list").read_text(encoding="utf-8").splitlines()
    return SiteNames(rules, chosen(lines_of(listed), masked))
