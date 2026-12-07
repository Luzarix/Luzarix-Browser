"""The page model over Chromium's page content extraction (WU-A-08). The engine runs offscreen; the dev driver takes
page models (`tracer` steps) one after another and writes them with each one's phase times.

- `local`: a page served from memory with a form, an open and a closed shadow tree, a same-origin and a cross-site
  iframe; checks what the model must hold and that the page saw nothing (no DOM change, no event, no new global).
- `sites`: reference sites over this computer's network; times of the interactive scope with and without selectors,
  nodes, frames, cross-origin frames, shadow nodes.
Every model is validated against docs/tracer.schema.json.

Usage: python engine/build/tracer_check.py --out <folder> [--exe <chrome.exe>] [--only local|sites]
"""

from __future__ import annotations

import argparse
import json
import statistics
import sys
import time
from pathlib import Path

import jsonschema

import common
from engine_session import Pages, Session

TESTS = common.ENGINE / "tests" / "tracer"
SCHEMA = common.ENGINE.parent / "docs" / "tracer.schema.json"
ARGS = ["--luzarix-window=offscreen", "--window-size=1280,800", "--do-not-de-elevate"]
SITES = ["https://en.wikipedia.org/wiki/Web_browser", "https://github.com/chromium/chromium",
         "https://www.bbc.com/news", "https://www.youtube.com/", "https://www.reddit.com/",
         "https://www.amazon.com/", "https://www.booking.com/",
         "https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input",
         "https://www.w3schools.com/html/html_iframe.asp", "https://www.microsoft.com/en-us/"]
STEPS = [{"wait_ms": 8000}, {"tracer": "interactive", "repeat": 12, "selectors": True}, {"wait_ms": 20000},
         {"tracer": "plain", "repeat": 6, "selectors": False}, {"wait_ms": 15000},
         {"tracer": "full", "repeat": 1, "scope": "full", "selectors": False}]


def run_engine(exe: Path, url: str, out: Path, steps: list, names: list[str], seconds: float,
               also=lambda: True) -> dict:
    """Runs the engine on `url` with the dev driver's `steps` until the tracer files are written and `also()` holds;
    returns the files by name."""
    out.mkdir(parents=True, exist_ok=True)
    for name in names:
        (out / f"{name}.json").unlink(missing_ok=True)
    (out / "actions.json").write_text(json.dumps(steps), encoding="utf-8")
    session = Session(exe, ARGS + [f"--luzarix-dev-actions={out / 'actions.json'}", f"--luzarix-dev-output={out}"])
    try:
        session.start(url)
        end = time.monotonic() + seconds
        while time.monotonic() < end and not (all((out / f"{n}.json").exists() for n in names) and also()):
            time.sleep(0.5)
        time.sleep(1)
    finally:
        session.stop()
    found = {}
    for name in names:
        path = out / f"{name}.json"
        if path.exists():
            found[name] = json.loads(path.read_text(encoding="utf-8"))
    return found


def totals(run: dict) -> list[float]:
    return [sum(phases) for phases in run.get("times_ms", [])]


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


def local_run(exe: Path, out: Path, steps: list, names: list[str]) -> tuple[dict, dict | None]:
    """One run on the local page: the tracer files and what the page saw (DOM changes, events, globals)."""
    pages = Pages({f"/{p.name}": p.read_bytes() for p in TESTS.glob("*.html")})
    other = f"http://localhost:{pages.server.server_port}"
    try:
        found = run_engine(exe, pages.url(f"/page.html?other={other}&report_ms=9000"), out, steps, names, 60,
                           also=lambda: bool(pages.reports))
    finally:
        pages.close()
    return found, (pages.reports[0] if pages.reports else None)


def local(exe: Path, out: Path, validator) -> dict:
    """The local page with 20 models taken, and once without the tracer: the page must see the same."""
    _, control = local_run(exe, out / "control", [{"wait_ms": 2500}], [])
    found, seen = local_run(exe, out / "local", [{"wait_ms": 2500}, {"tracer": "local", "repeat": 20}], ["local"])
    model = found.get("local", {}).get("model", {})
    by_text = {(n.get("role"), n.get("name")): n for n in model.get("nodes", [])}
    return {"summary": summary(model), "times_ms": totals(found.get("local", {})),
            "schema_errors": schema_errors(model, validator), "page_saw": seen, "page_saw_without_tracer": control,
            "same_as_without_tracer": seen == control,
            "has": {"email": ("textbox", "Email") in by_text, "sign_in": ("button", "Sign in") in by_text,
                    "open_shadow_button": ("button", "Menu") in by_text,
                    "closed_shadow_input": ("textbox", "Code") in by_text,
                    "frame_button": ("button", "Accept") in by_text, "cross_link": ("link", "Terms") in by_text},
            "model": model}


def sites(exe: Path, out: Path, validator, urls: list[str]) -> list[dict]:
    results = []
    for index, url in enumerate(urls):
        found = run_engine(exe, url, out / f"site-{index}", STEPS, ["interactive", "plain", "full"], 120)
        entry = {"url": url}
        for name, run in found.items():
            model = run.get("model", {})
            entry[name] = {"times_ms": [round(t, 1) for t in totals(run)], "p95_ms": round(p95(totals(run)), 1),
                           "failures": run.get("failures"), "redacted_frames": run.get("redacted_frames"),
                           "summary": summary(model), "schema_errors": schema_errors(model, validator),
                           "title": model.get("title")}
        results.append(entry)
        print(json.dumps({k: (v if k == "url" else {"p95_ms": v.get("p95_ms"), **v.get("summary", {})})
                          for k, v in entry.items()}), flush=True)
    return results


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--only", choices=["local", "sites"])
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    validator = jsonschema.Draft202012Validator(json.loads(SCHEMA.read_text(encoding="utf-8")))
    result = {}
    if args.only in (None, "local"):
        result["local"] = local(args.exe, args.out, validator)
        print(json.dumps({k: v for k, v in result["local"].items() if k != "model"}, indent=1), flush=True)
    if args.only in (None, "sites"):
        result["sites"] = sites(args.exe, args.out, validator, SITES)
    (args.out / "tracer.json").write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
