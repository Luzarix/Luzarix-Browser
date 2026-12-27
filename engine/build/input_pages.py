"""Input on every kind of page, a part of `input_check.py`. Input waits for a page's first drawing (`input_early.py`);
a page that is no ordinary document must not hold it up: a blank one, a picture, a text, a document of the PDF viewer,
the source of a page, an error page, a page of the browser itself. Each is opened and pressed at once.
"""

from __future__ import annotations

import base64
import json
import time
from pathlib import Path

from engine_session import Pages
from lbc_host import EngineError, Host, Route
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000a03c"
PICTURE = base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5E"
                           "rkJggg==")
PDF = (b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n"
       b"3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 300 300]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n")
SERVED = {"/start": b"<!doctype html><title>start</title>text", "/picture.png": PICTURE, "/text.txt": b"text",
          "/document.pdf": PDF, "/empty": b"<!doctype html>",
          "/unseen": b"<!doctype html><style>html{display:none}</style>nothing to see",
          "/drawing.svg": b'<svg xmlns="http://www.w3.org/2000/svg"><circle r="40" fill="red"/></svg>'}
# Pages without an address of the check's server; port 1 is one that Chrome never opens.
ELSEWHERE = ("about:blank", "data:text/html,<p>text", "http://127.0.0.1:1/", "chrome://version/", "chrome://settings/")
AT = {"x": 200, "y": 150, "button": "left", "click_count": 1}
STEPS = [("input.mouse", {"event": {"action": "click", **AT}}),
         ("input.key", {"event": {"action": "press", "code": "ArrowDown"}})]
# Seconds: a page that draws nothing takes ten; a slow runner needs one or two for a page of the browser.
LONGEST = 5


def pressed(host: Host, page: str, url: str) -> dict:
    """How long the input of a page took that was opened a moment ago, and what went wrong with it."""
    asked = {"profile": PROFILE, "page": page}
    try:
        host.call("pages.navigate", {**asked, "url": url}, timeout=30)
    except EngineError as error:   # the error page is a page as well
        if "127.0.0.1:1/" not in url:
            return {"took": None, "problem": f"not opened: {error}"}
    begun = time.monotonic()
    try:
        for method, params in STEPS:
            host.call(method, {**asked, **params}, timeout=30)
    except EngineError as error:
        return {"took": round(time.monotonic() - begun, 2), "problem": str(error)}
    return {"took": round(time.monotonic() - begun, 2), "problem": None}


def checks(seen: dict[str, dict]) -> dict:
    held = sorted(name for name, each in seen.items() if each["problem"] or each["took"] > LONGEST)
    return {"input reaches every kind of page at once": bool(seen) and not held}


def play(exe: Path, route: Route, model_file: Path) -> dict:
    """What every page did: {pages, checks}."""
    pages = Pages(SERVED)
    host = Host(exe, work_folder("lb-input-pages-"), route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(model_file.read_text(encoding="utf-8")), host.profile_dir,
                  [pages.url("/start")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        served = {path: pages.url(path) for path in SERVED} | {"source": "view-source:" + pages.url("/start")}
        seen = {name: pressed(host, page, url) for name, url in (served | {url: url for url in ELSEWHERE}).items()}
    finally:
        host.stop()
        pages.close()
    return {"pages": seen, "checks": checks(seen)}
