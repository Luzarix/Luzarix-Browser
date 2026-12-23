"""The readable text of a page, from the two sources a run has.

The engine gives the page model of `tracer.snapshot` (docs/tracer.md): the text runs in document order, no page
script involved. Chrome for Testing gives `document.body.innerText`. Both end up as a list of lines; `blob` joins them
into one whitespace-collapsed text, the form the comparison reads, because the two sources cut lines differently.
"""

from __future__ import annotations

import re

SPACES = re.compile(r"\s+")
# Roles whose accessible name is shown text the page itself has no text run for (a field's label, an image's alt).
NAMED_ROLES = {"textbox", "searchbox", "combobox", "checkbox", "radio", "switch", "slider", "spinbutton", "img"}


def collapse(text: str) -> str:
    return SPACES.sub(" ", text).strip()


def model_lines(model: dict) -> list[str]:
    """Text runs of a `lbt/1` page model in document order, a run repeating the one before it dropped, plus the
    names of the controls that have no text of their own."""
    lines: list[str] = []
    for node in model.get("nodes") or []:
        role = node.get("role")
        if role == "text":
            text = collapse(str(node.get("text") or ""))
        elif role in NAMED_ROLES:
            text = collapse(str(node.get("name") or ""))
        else:
            continue
        if text and (not lines or lines[-1] != text):
            lines.append(text)
    return lines


def inner_text_lines(text: str) -> list[str]:
    """Lines of `document.body.innerText`: blank lines dropped, whitespace collapsed."""
    return [line for line in (collapse(part) for part in text.splitlines()) if line]


def blob(lines: list[str]) -> str:
    return collapse(" ".join(lines))


def read_lines(path) -> list[str]:
    """The lines of a saved page text file (one line per run)."""
    return [line for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
