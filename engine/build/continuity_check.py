"""WU-B2-06: a profile moved to another data folder is the same browser to a site (plan §4.6).

Both hosts run on one gateway route, as the service starts them (ADR 0008: an official engine opens no context without
one). Run 1 — host A opens the profile over `lbc/1` (model, data key, `restore_session`); the start page gets a session
cookie (HttpOnly, from the server) and a persistent one, a Local Storage token and an IndexedDB record, then moves on to
`/stay`. The context is flushed, its continuity digest taken, the host shut down.
The profile's `user-data` folder is copied to another place; host B (another host folder, so another `Local State`
and another installation key) opens the copy with the same data key and no start pages.
Pass: the session brings `/stay` back, its request carries both cookies, the page reads its token and record and
sees the model (user agent, cores, time zone, screen) in both runs; the two digests are equal; the cookies are stored
under the data key (`l10`); tracked preferences were not reset.

Usage: python engine/build/continuity_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import secrets
import shutil
import sqlite3
import sys
import tempfile
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from surfaces_expect import expected

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
LOCKS = {"lockfile", "SingletonLock", "SingletonCookie", "SingletonSocket", "LOCK"}
SET = (b"<!doctype html><script>(async()=>{document.cookie='keep=k1;max-age=86400;path=/';"
       b"localStorage.setItem('token','t1');await new Promise(done=>{const r=indexedDB.open('lb',1);"
       b"r.onupgradeneeded=()=>r.result.createObjectStore('s');r.onsuccess=()=>{const t=r.result.transaction('s',"
       b"'readwrite');t.objectStore('s').put('r1','k');t.oncomplete=done;};});location.replace('/stay');})()</script>")
STAY = (b"<!doctype html><script>(async()=>{const idb=await new Promise(done=>{const r=indexedDB.open('lb',1);"
        b"r.onupgradeneeded=()=>r.result.createObjectStore('s');r.onsuccess=()=>{const g=r.result.transaction('s')"
        b".objectStore('s').get('k');g.onsuccess=()=>done(g.result||null);};});fetch('/report',{method:'POST',"
        b"body:JSON.stringify({cookie:document.cookie,token:localStorage.getItem('token'),idb,"
        b"ua:navigator.userAgent,cores:navigator.hardwareConcurrency,"
        b"tz:Intl.DateTimeFormat().resolvedOptions().timeZone,screen:[screen.width,screen.height,"
        b"screen.availWidth,screen.availHeight,devicePixelRatio]})});})()</script>")


def run(exe: Path, host_dir: Path, route: Route, opening: tuple, pages: Pages, reports: int) -> dict:
    """One host run on the route: open the context (`profile`, `user_data`, `key`, `urls`), wait for `/stay` to
    report, flush, digest, close, shut down."""
    profile, user_data, key, urls = opening
    host = Host(exe, host_dir, route=route)
    try:
        host.start()
        host.open(profile, json.loads(MODEL.read_text(encoding="utf-8")), user_data, urls, data_key=key)
        if not pages.wait(reports, 60):
            raise TimeoutError("/stay did not report")
        host.call("contexts.flush", {"profile": profile})
        digest = host.call("contexts.digest", {"profile": profile})
        host.call("contexts.close", {"profile": profile, "flush": True})
        return digest
    finally:
        host.stop()


def model_seen(report: dict) -> bool:
    """The page saw the context's model, not Chrome's own values."""
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    want = expected(model, common.Pins.read().chromium)
    screen = model["device"]["screens"][0]
    return (report.get("ua"), report.get("cores"), report.get("tz"), report.get("screen")) == (
        want["user_agent"], want["hardware_concurrency"], want["timezone"],
        [screen["width"], screen["height"], screen["avail_width"], screen["avail_height"], screen["dpr"]])


def stored_tags(user_data: Path) -> set[str]:
    copy = Path(tempfile.mkdtemp()) / "Cookies"
    shutil.copy(user_data / "Default" / "Network" / "Cookies", copy)
    with sqlite3.connect(copy) as connection:
        rows = connection.execute("SELECT encrypted_value FROM cookies").fetchall()
    return {bytes(row[0][:3]).decode(errors="replace") for row in rows}


def preferences_reset(user_data: Path) -> bool:
    preferences = json.loads((user_data / "Default" / "Preferences").read_text(encoding="utf-8"))
    return "preference_reset_time" in preferences.get("prefs", {})


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    work = Path(tempfile.mkdtemp(prefix="lb-continuity-"))
    # `/stay` is never cached: the restored tab must ask for it again, so its request shows the session came back and
    # carries the cookies of the moved profile (from the HTTP cache it would make no request at all).
    pages = Pages({"/set": SET, "/stay": STAY},
                  headers={"/set": {"Set-Cookie": "sid=s1; Path=/; HttpOnly; SameSite=Lax"},
                           "/stay": {"Cache-Control": "no-store"}})
    key, profile = secrets.token_bytes(32), "00000000-0000-4000-8000-00000000b206"
    first, moved = work / "a" / "user-data", work / "b" / "user-data"
    route = Route()
    try:
        digest_a = run(args.exe, work / "host-a", route, (profile, first, key, [pages.url("/set")]), pages, 1)
        shutil.copytree(first, moved, ignore=lambda _, names: [n for n in names if n in LOCKS])
        digest_b = run(args.exe, work / "host-b", route, (profile, moved, key, []), pages, 2)
        stay = [r for r in pages.requests if r["path"] == "/stay"]
        result = {"first": pages.reports[0], "moved": pages.reports[1],
                  "moved_request_cookie": stay[-1]["headers"].get("cookie", ""),
                  "digests_equal": digest_a == digest_b, "digest_a": digest_a, "digest_b": digest_b,
                  "stored_tags": sorted(stored_tags(moved)), "preferences_reset": preferences_reset(moved)}
    finally:
        pages.close()
        route.close()
    moved_report = result["moved"]
    checks = {"session restored /stay": len([r for r in pages.requests if r["path"] == "/stay"]) >= 2,
              "both cookies sent": all(c in result["moved_request_cookie"] for c in ("sid=s1", "keep=k1")),
              "local storage": moved_report.get("token") == "t1", "indexeddb": moved_report.get("idb") == "r1",
              "digests equal": result["digests_equal"], "cookies under the data key": result["stored_tags"] == ["l10"],
              "preferences kept": not result["preferences_reset"],
              "model in the page": model_seen(result["first"]) and model_seen(moved_report)}
    result["checks"] = checks
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "continuity.json").write_text(json.dumps(result, indent=1), encoding="utf-8")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    shutil.rmtree(work, ignore_errors=True)
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
