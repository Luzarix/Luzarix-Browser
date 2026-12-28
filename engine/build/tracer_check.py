"""The page model over Chromium's page content extraction, taken the service's way: `tracer.snapshot` over
`lbc/1` of an offscreen context on a gateway route; each call is timed from the check.

- `local`: a page served from memory with a form, an open and a closed shadow tree, a same-origin and a cross-site
  iframe; checks what the model must hold and that the page saw nothing (no DOM change, no event, no new global)
  compared with a run that takes no model.
- `sites`: reference sites over the network, one after another in one context; times of the interactive and the full
  scope, nodes, frames, cross-origin frames, shadow nodes.
- `restless`: a page that is reloaded over and over, asked while its cross-site frame gets a process of its own, and one
  whose cross-site frame never pauses: every question is answered, the first ones at once.
Every model is validated against docs/reference/tracer.schema.json.

Pass: the local model holds every expected node, no model breaks the schema, the page saw the same with and without
the tracer, no question stays without an answer. Site times and sizes are reported.

Usage: python engine/build/tracer_check.py --out <folder> [--exe <chrome.exe>] [--only local|sites|restless]
"""

from __future__ import annotations

import argparse
import json
import statistics
import sys
import threading
import time
from pathlib import Path

import jsonschema

import common
from engine_session import Pages
from lbc_host import Host, Route
from work_folder import work_folder

TESTS = common.ENGINE / "tests" / "tracer"
SCHEMA = common.ENGINE.parent / "docs" / "reference" / "tracer.schema.json"
MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000a080"
SITES = ["https://en.wikipedia.org/wiki/Web_browser", "https://github.com/chromium/chromium",
         "https://www.bbc.com/news", "https://www.youtube.com/", "https://www.reddit.com/",
         "https://www.amazon.com/", "https://www.booking.com/",
         "https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input",
         "https://www.w3schools.com/html/html_iframe.asp", "https://www.microsoft.com/en-us/"]
SETTLE_SECONDS = 8
INTERACTIVE_REPEAT = 12
# How often the page is reloaded (a frame is just being replaced in about one of ten); the longest answer (ms) then, and
# with a frame that never pauses, which Chromium's extraction waits ten seconds for.
RELOADS, AT_ONCE, WITH_A_BUSY_FRAME = 40, 3000, 17000
RESTLESS = "<!doctype html><title>t</title><button>One</button><iframe src='{other}/{frame}'></iframe>"
BUSY = b"<!doctype html><script>setTimeout(() => { while (true); }, 300);</script>"


class Context:
    """One host on the route with one context; `page` is its first tab."""

    def __init__(self, exe: Path, route: Route, url: str):
        self.host = Host(exe, work_folder("lb-tracer-"), route=route)
        self.host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        self.host.open(PROFILE, model, self.host.profile_dir, [url], restore_session=False)
        self.page = self.host.wait_event("page.created", 30)["page"]["id"]

    def snapshots(self, scope: str, repeat: int) -> tuple[list[float], dict]:
        """`repeat` models of `scope`: each call's time in ms and the last model."""
        times, model = [], {}
        for _ in range(repeat):
            started = time.perf_counter()
            answer = self.host.call("tracer.snapshot", {"profile": PROFILE, "page": self.page, "scope": scope},
                                    timeout=60)
            times.append(round((time.perf_counter() - started) * 1000, 1))
            model = answer["model"]
        return times, model

    def close(self) -> None:
        self.host.stop()


def p95(values: list[float]) -> float:
    return statistics.quantiles(values, n=20)[-1] if len(values) >= 2 else (values[0] if values else 0.0)


def summary(model: dict) -> dict:
    nodes = model.get("nodes", [])
    return {"nodes": len(nodes), "frames": len(model.get("frames", [])),
            "cross_origin_frames": sum(1 for f in model.get("frames", []) if f.get("cross_origin")),
            "shadow_open": sum(1 for n in nodes if n.get("shadow") == "open"),
            "shadow_closed": sum(1 for n in nodes if n.get("shadow") == "closed"),
            "with_selectors": sum(1 for n in nodes if n.get("selectors"))}


def schema_errors(model: dict, validator) -> list[str]:
    return [f"{'/'.join(map(str, e.path))}: {e.message}"[:200] for e in validator.iter_errors(model)][:5]


def local_run(exe: Path, route: Route, repeat: int) -> tuple[list[float], dict, dict | None]:
    """One run on the local page: call times, the last model and what the page saw (DOM changes, events, globals)."""
    pages = Pages({f"/{p.name}": p.read_bytes() for p in TESTS.glob("*.html")})
    other = f"http://localhost:{pages.server.server_port}"
    ready = threading.Event()

    def told(_) -> tuple[int, dict, bytes]:
        ready.set()
        return 204, {}, b""

    pages.answers["/ready"] = told
    context = Context(exe, route, pages.url(f"/page.html?tell=1&other={other}&report_ms=6000"))
    try:
        if not ready.wait(30):
            raise RuntimeError("the page did not get ready: loaded and focused")
        times, model = context.snapshots("interactive", repeat) if repeat else ([], {})
        pages.wait(1, 30)
        if repeat:
            # The cross-site frame (another renderer process) may still be loading during the timed snapshots: the
            # model checked for content is taken once the page has reported, with every frame in.
            _, model = context.snapshots("interactive", 1)
    finally:
        context.close()
        pages.close()
    return times, model, (pages.reports[0] if pages.reports else None)


def same_seen(one: dict, other: dict | None) -> bool:
    """Whether a page saw the same twice; `when` only says at what time, for whoever looks for the cause."""
    return other is not None and {**one, "when": []} == {**other, "when": []}


def local(exe: Path, route: Route, validator) -> dict:
    """The local page with 20 models taken, and once without the tracer: the page must see the same."""
    _, _, control = local_run(exe, route, 0)
    times, model, seen = local_run(exe, route, 20)
    by_text = {(n.get("role"), n.get("name")): n for n in model.get("nodes", [])}
    return {"summary": summary(model), "times_ms": times, "schema_errors": schema_errors(model, validator),
            "page_saw": seen, "page_saw_without_tracer": control,
            "same_as_without_tracer": seen is not None and same_seen(seen, control),
            "has": {"email": ("textbox", "Email") in by_text, "sign_in": ("button", "Sign in") in by_text,
                    "open_shadow_button": ("button", "Menu") in by_text,
                    "closed_shadow_input": ("textbox", "Code") in by_text,
                    "frame_button": ("button", "Accept") in by_text, "cross_link": ("link", "Terms") in by_text},
            "model": model}


def restless(exe: Path, route: Route) -> dict:
    """The longest answer in ms on a page that is replaced all the time and on one with a frame that never pauses."""
    pages = Pages({"/cross.html": (TESTS / "cross.html").read_bytes(), "/busy.html": BUSY})
    other = f"http://localhost:{pages.server.server_port}"
    for name in ("cross", "busy"):
        pages.pages[f"/{name}"] = RESTLESS.format(other=other, frame=f"{name}.html").encode()
    context = Context(exe, route, pages.url("/cross"))
    try:
        longest = 0.0
        for _ in range(RELOADS):
            context.host.call("pages.reload", {"profile": PROFILE, "page": context.page, "wait": "commit"})
            longest = max(longest, *context.snapshots("interactive", 1)[0])
        context.host.call("pages.navigate", {"profile": PROFILE, "page": context.page, "url": pages.url("/busy")})
        time.sleep(1)
        times, model = context.snapshots("interactive", 1)
        button = any(node.get("name") == "One" for node in model["nodes"])
        return {"replaced_ms": longest, "busy_ms": times[0], "button": button}
    finally:
        context.close()
        pages.close()


def sites(exe: Path, route: Route, validator, urls: list[str]) -> list[dict]:
    results = []
    context = Context(exe, route, "about:blank")
    try:
        for url in urls:
            entry: dict = {"url": url}
            try:
                context.host.call("pages.navigate", {"profile": PROFILE, "page": context.page, "url": url,
                                                     "timeout_ms": 30000}, timeout=40)
                time.sleep(SETTLE_SECONDS)
                for scope, repeat in (("interactive", INTERACTIVE_REPEAT), ("full", 1)):
                    times, model = context.snapshots(scope, repeat)
                    entry[scope] = {"times_ms": times, "p95_ms": round(p95(times), 1), "summary": summary(model),
                                    "schema_errors": schema_errors(model, validator), "title": model.get("title")}
            except Exception as problem:  # a slow or refusing site is reported, not a failure of the tracer
                entry["problem"] = str(problem)[:300]
            results.append(entry)
            print(json.dumps({k: (v if k in ("url", "problem") else {"p95_ms": v.get("p95_ms"), **v["summary"]})
                              for k, v in entry.items()}), flush=True)
    finally:
        context.close()
    return results


def failures(result: dict) -> list[str]:
    found = []
    if "local" in result:
        found += [f"local: no {name}" for name, present in result["local"]["has"].items() if not present]
        found += [f"local schema: {e}" for e in result["local"]["schema_errors"]]
        if not result["local"]["same_as_without_tracer"]:
            found.append("local: the page saw the tracer")
    if "restless" in result:
        seen = result["restless"]
        found += [f"restless: {name} answered after {seen[name]} ms"
                  for name, most in (("replaced_ms", AT_ONCE), ("busy_ms", WITH_A_BUSY_FRAME)) if seen[name] > most]
        found += [] if seen["button"] else ["restless: the page beside a busy frame is missing"]
    for entry in result.get("sites", []):
        for scope in ("interactive", "full"):
            found += [f"{entry['url']} {scope} schema: {e}" for e in entry.get(scope, {}).get("schema_errors", [])]
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--only", choices=["local", "sites", "restless"])
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    validator = jsonschema.Draft202012Validator(json.loads(SCHEMA.read_text(encoding="utf-8")))
    result = {}
    route = Route()
    try:
        if args.only in (None, "local"):
            result["local"] = local(args.exe, route, validator)
            print(json.dumps({k: v for k, v in result["local"].items() if k != "model"}, indent=1), flush=True)
        if args.only in (None, "restless"):
            result["restless"] = restless(args.exe, route)
            print(json.dumps(result["restless"]), flush=True)
        if args.only in (None, "sites"):
            result["sites"] = sites(args.exe, route, validator, SITES)
    finally:
        route.close()
    result["failures"] = failures(result)
    (args.out / "tracer.json").write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    for problem in result["failures"]:
        print(f"FAIL {problem}")
    return 1 if result["failures"] else 0


if __name__ == "__main__":
    sys.exit(main())
