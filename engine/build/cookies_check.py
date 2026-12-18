"""Cookies and stored data of a context over `lbc/1` (`cookies.get / set / delete`, `storage.clear`), on a gateway
route (ADR 0008): a page sets a cookie by script; `cookies.set` adds two (one HttpOnly); `cookies.get` lists all
three with their attributes, also filtered by URL; the next page sees the script-visible ones; `cookies.delete`
removes one by name; `storage.clear` removes the rest, by origin and in whole; an unknown kind is refused.

Usage: python engine/build/cookies_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host, Route

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000c00c"
REPORT = b"fetch('/report',{method:'POST',body:JSON.stringify({cookie:document.cookie})})"
FIRST = b"<!doctype html><script>document.cookie='page=1;max-age=86400;path=/';" + REPORT + b"</script>"
READ = b"<!doctype html><script>" + REPORT + b"</script>"


def names(answer: dict) -> list[str]:
    return sorted(cookie["name"] for cookie in answer["cookies"])


def refused(host: Host, method: str, params: dict) -> str | None:
    """The error kind of a call that must fail (None: it did not)."""
    try:
        host.call(method, params)
    except EngineError as error:
        return error.kind
    return None


def exercise(host: Host, pages: Pages, page: str) -> dict:
    """The calls of the check; returns what each gave."""
    host_name = "127.0.0.1"
    expires = round(time.time()) + 86400
    added = [{"name": "api", "value": "v1", "domain": host_name, "path": "/", "expires": expires},
             {"name": "lax", "value": "2", "domain": host_name, "path": "/", "http_only": True, "same_site": "lax"}]
    out: dict = {"requested_expires": expires,
                 "set": host.call("cookies.set", {"profile": PROFILE, "cookies": added})}
    listed = host.call("cookies.get", {"profile": PROFILE})
    out["get"] = listed["cookies"]
    out["by_url"] = names(host.call("cookies.get", {"profile": PROFILE, "urls": [pages.url("/read")]}))
    out["other_url"] = names(host.call("cookies.get", {"profile": PROFILE, "urls": ["https://example.org/"]}))
    host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": pages.url("/read")})
    out["page_saw"] = pages.reports[1]["cookie"] if pages.wait(2, 60) else None
    out["deleted"] = host.call("cookies.delete", {"profile": PROFILE, "name": "api"})["count"]
    out["after_delete"] = names(host.call("cookies.get", {"profile": PROFILE}))
    origin = pages.url("")
    by_origin = {"profile": PROFILE, "types": ["local_storage", "indexed_db", "cookies"], "origins": [origin]}
    out["cleared_origin"] = host.call("storage.clear", by_origin)["count"]
    out["after_origin_clear"] = names(host.call("cookies.get", {"profile": PROFILE}))
    out["cleared_all"] = host.call("storage.clear", {"profile": PROFILE, "types": ["cookies", "http_cache"]})["count"]
    out["unknown_kind"] = refused(host, "storage.clear", {"profile": PROFILE, "types": ["everything"]})
    out["bad_cookie"] = host.call("cookies.set", {"profile": PROFILE, "cookies": [{"name": "x", "domain": ""}]})
    return out


def verdict(out: dict) -> dict[str, bool]:
    by_name = {cookie["name"]: cookie for cookie in out["get"]}
    api, lax = by_name.get("api", {}), by_name.get("lax", {})
    return {
        "set counts both cookies": out["set"] == {"count": 2},
        "get lists the page's and the set cookies": sorted(by_name) == ["api", "lax", "page"],
        "attributes come back": abs(api.get("expires", 0) - out["requested_expires"]) < 2 and lax.get("http_only") is True
        and lax.get("same_site") == "lax" and "created" in api,
        "a URL filter keeps the cookies sent to it": out["by_url"] == ["api", "lax", "page"] and out["other_url"] == [],
        "the page sees the cookies scripts may read": sorted((out["page_saw"] or "").split("; ")) == ["api=v1", "page=1"],
        "delete by name": out["deleted"] == 1 and out["after_delete"] == ["lax", "page"],
        "clear by origin takes the origin's cookies": out["cleared_origin"] == 3 and out["after_origin_clear"] == [],
        "clear counts the kinds": out["cleared_all"] == 2,
        "an unknown kind is refused": out["unknown_kind"] == "invalid_params",
        "an invalid cookie is left out": out["bad_cookie"] == {"count": 0},
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    pages = Pages({"/": FIRST, "/read": READ})
    route = Route()
    host = Host(args.exe, Path(tempfile.mkdtemp(prefix="lb-cookies-host-")), route=route)
    out: dict = {}
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        user_data = Path(tempfile.mkdtemp(prefix="lb-cookies-")) / "user-data"
        host.open(PROFILE, model, user_data, [pages.url("/")], restore_session=False)
        page = host.wait_event("page.created", 60)["page"]["id"]
        if pages.wait(1, 60):
            out = exercise(host, pages, page)
    finally:
        host.stop()
        route.close()
        pages.close()
    checks = verdict(out) if out else {"the first page loaded": False}
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    (args.out / "cookies.json").write_text(json.dumps({"checks": checks, "calls": out}, indent=1), encoding="utf-8")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
