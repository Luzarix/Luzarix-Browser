"""The readable text of a page, from the two sources a run has.

The engine gives the readable text of `tracer.snapshot` (docs/reference/tracer.md, scope `text`), no page script
involved. Chrome for Testing gives `document.body.innerText`. Both end up as a list of lines; `blob` joins them into one
whitespace-collapsed text, the form the comparison reads, because the two sources cut lines differently.
"""

from __future__ import annotations

import re

SPACES = re.compile(r"\s+")
# Where the text of a frame starts in the readable text (docs/reference/tracer.md): `innerText` has the main document
# only.
FRAME = re.compile(r"frame f\d+ ")


def collapse(text: str) -> str:
    return SPACES.sub(" ", text).strip()


def reading_lines(text: str) -> tuple[list[str], bool]:
    """Lines of the main document in the readable text of a page, and whether the page was cut."""
    lines = text.splitlines()[1:]  # after the line that names the page
    truncated = lines[-1:] == ["truncated"]
    end = next((index for index, line in enumerate(lines) if FRAME.match(line)), len(lines) - truncated)
    return [line for line in map(collapse, lines[:end]) if line], truncated


def inner_text_lines(text: str) -> list[str]:
    """Lines of `document.body.innerText`: blank lines dropped, whitespace collapsed."""
    return [line for line in (collapse(part) for part in text.splitlines()) if line]


def blob(lines: list[str]) -> str:
    return collapse(" ".join(lines))


def read_lines(path) -> list[str]:
    """The lines of a saved page text file (one line per run)."""
    return [line for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
