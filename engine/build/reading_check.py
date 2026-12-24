"""Queries and the readable text of a page (`tracer.query` WU-B5-03, scope `text` WU-B5-05), asked the service's way:
over `lbc/1` of an offscreen context on a gateway route, on the tracer check's local page.

Pass: every query of `QUERIES` finds exactly its nodes, through open and closed shadow trees and a cross-site frame;
a selector that does not parse is refused; the readable text holds every text of the page whole, a paragraph longer
than the other scopes' 1000 characters included, and no password; `max_nodes` cuts and says so; every model keeps to
docs/tracer.schema.json.

Usage: python engine/build/reading_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path
from typing import Callable

import jsonschema

import common
from engine_session import Pages
from lbc_host import EngineError, Route
from tracer_check import PROFILE, SCHEMA, TESTS, Context, schema_errors

LONG_WORDS = 400  # "word0 word1 …": about 3000 characters
FRAME = {"css": "#terms"}  # in the cross-site frame
# Query → what each found node must hold, in document order.
QUERIES: list[tuple[str, dict, list[dict]]] = [
    ("css", {"css": "#email"}, [{"role": "textbox", "name": "Email"}]),
    ("css of an open shadow tree", {"css": "#menu"}, [{"role": "button", "name": "Menu", "shadow": "open"}]),
    ("css of a closed shadow tree", {"css": "#code"}, [{"role": "textbox", "name": "Code", "shadow": "closed"}]),
    ("css of a cross-site frame", FRAME, [{"role": "link", "name": "Terms"}]),
    ("css without a node", {"css": "#nothing"}, []),
    ("xpath", {"xpath": "//button[@data-testid='sign-in']"}, [{"role": "button", "name": "Sign in"}]),
    ("text", {"text": {"text": "same-ORIGIN  frame"}}, [{}]),
    ("exact text", {"text": {"text": "Sign", "exact": True}}, []),
    ("role", {"role": {"role": "checkbox"}}, [{"role": "checkbox"}]),
    ("role and name", {"role": {"role": "button", "name": "accept"}}, [{"role": "button", "name": "Accept"}]),
]
BROKEN = [{"css": "a[["}, {"xpath": "//a["}]
READABLE = ["Sign in", "Remember me", "Help", "Menu", "Same-origin frame", "Cross-site frame", "Terms"]
SECRET = "secret"


def long_text() -> str:
    return " ".join(f"word{number}" for number in range(LONG_WORDS))


def page() -> bytes:
    """The tracer's page with a long paragraph at its end."""
    source = (TESTS / "page.html").read_text(encoding="utf-8")
    return source.replace("</body>", f"<p id=\"long\">{long_text()}</p>\n</body>").encode("utf-8")


def query_problems(name: str, wanted: list[dict], nodes: list[dict]) -> list[str]:
    if len(nodes) != len(wanted):
        return [f"{name}: {len(nodes)} nodes instead of {len(wanted)}"]
    return [f"{name}: {key} is {node.get(key)!r} instead of {value!r}"
            for node, expected in zip(nodes, wanted) for key, value in expected.items() if node.get(key) != value]


def text_problems(model: dict) -> list[str]:
    texts = [node.get("text", "") for node in model.get("nodes", [])]
    found = [f"readable text: no {text!r}" for text in READABLE if text not in texts]
    if long_text() not in texts:
        found.append("readable text: the long paragraph is not whole")
    if any(node.get("role") != "text" for node in model.get("nodes", [])):
        found.append("readable text: a node that is no text run")
    if any(SECRET in text for text in texts):
        found.append("readable text: a password")
    return found


def cut_problems(model: dict, most: int) -> list[str]:
    nodes = len(model.get("nodes", []))
    return [] if nodes == most and model.get("truncated") else [
        f"max_nodes {most}: {nodes} nodes, truncated {model.get('truncated')}"]


def ask(context: Context, method: str, params: dict) -> dict:
    return context.host.call(method, {"profile": PROFILE, "page": context.page, **params}, timeout=60)


def refused(context: Context, query: dict) -> bool:
    try:
        ask(context, "tracer.query", {"query": query})
    except EngineError as error:
        return error.kind == "invalid_params"
    return False


def wait_for_frames(find: Callable[[dict], list], limit: float = 20, pause: float = 0.25) -> bool:
    """Waits for the page's slowest part, the cross-site frame: a process of its own that a busy machine starts late.
    A frame that never comes is left to the queries, which report it."""
    end = time.monotonic() + limit
    while not find(FRAME):
        if time.monotonic() > end:
            return False
        time.sleep(pause)
    return True


def run(exe: Path, route: Route) -> dict:
    """What the engine answers on the page."""
    files = {f"/{p.name}": p.read_bytes() for p in TESTS.glob("*.html")}
    pages = Pages({**files, "/page.html": page()})
    other = f"http://localhost:{pages.server.server_port}"
    context = Context(exe, route, pages.url(f"/page.html?other={other}&report_ms=1500"))
    try:
        pages.wait(1, 30)
        wait_for_frames(lambda query: ask(context, "tracer.query", {"query": query})["nodes"])
        return {"queries": {name: ask(context, "tracer.query", {"query": query})["nodes"]
                            for name, query, _ in QUERIES},
                "refused": [refused(context, query) for query in BROKEN],
                "text": ask(context, "tracer.snapshot", {"scope": "text"})["model"],
                "cut": ask(context, "tracer.snapshot", {"scope": "full", "max_nodes": 5})["model"]}
    finally:
        context.close()
        pages.close()


def failures(answers: dict, validator) -> list[str]:
    found = []
    for name, _, wanted in QUERIES:
        found += query_problems(name, wanted, answers["queries"][name])
    found += [f"not refused: {query}" for query, ok in zip(BROKEN, answers["refused"]) if not ok]
    found += text_problems(answers["text"]) + cut_problems(answers["cut"], 5)
    for scope in ("text", "cut"):
        found += [f"{scope} schema: {error}" for error in schema_errors(answers[scope], validator)]
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    try:
        answers = run(args.exe or common.dev_exe(), route)
    finally:
        route.close()
    validator = jsonschema.Draft202012Validator(json.loads(SCHEMA.read_text(encoding="utf-8")))
    problems = failures(answers, validator)
    (args.out / "reading.json").write_text(
        json.dumps({"failures": problems, **answers}, indent=1, ensure_ascii=False), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(QUERIES)} queries, {len(answers['text'].get('nodes', []))} text runs, {len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
