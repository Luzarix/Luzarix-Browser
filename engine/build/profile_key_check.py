"""The profile's data key (spike A-04, plan §4.6), driven the service's way: a context opened over `lbc/1` with a key
(on a gateway route, ADR 0008) stores a cookie; its `user-data` folder is copied to other places and opened again with
the same key, with another key, and by the engine started without a control channel (so with no key at all). Only the
same key may read the cookie, and the stored value must carry the data key's tag (`l10`), not Chrome's DPAPI (`v10`)
or app-bound (`v20`) tags.

Usage: python engine/build/profile_key_check.py --out <file.json> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sqlite3
import sys
import tempfile
from pathlib import Path

import common
from engine_session import Pages, Session
from lbc_host import Host, Route

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000a04c"
# --do-not-de-elevate: from an elevated shell Chrome relaunches itself through the shell, losing the environment.
PLAIN_ARGS = ["--luzarix-window=offscreen", "--window-size=1280,800",
              "--screen-info={0,0 1920x1080 workAreaBottom=48}", "--do-not-de-elevate"]
SET = (b"<!doctype html><script>document.cookie='lzx='+location.search.slice(1)+';max-age=86400;path=/';"
       b"fetch('/report',{method:'POST',body:JSON.stringify({cookie:document.cookie})})</script>")
GET = b"<!doctype html><script>fetch('/report',{method:'POST',body:JSON.stringify({cookie:document.cookie})})</script>"
LOCKS = {"lockfile", "SingletonLock", "SingletonCookie", "SingletonSocket", "LOCK"}


def run_context(exe: Path, route: Route, user_data: Path, key: bytes, page: bytes, query: str) -> str | None:
    """Opens `user_data` over `lbc/1` with `key`; returns the cookie string the page saw (None: no report). The
    context is flushed before the host stops, so the cookie store is on disk."""
    pages = Pages({"/": page})
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-key-host-")), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, user_data, [pages.url(f"/?{query}")], restore_session=False, data_key=key)
        arrived = pages.wait(1, 60)
        host.call("contexts.flush", {"profile": PROFILE})
        host.call("contexts.close", {"profile": PROFILE, "flush": True})
    finally:
        host.stop()
        pages.close()
    return pages.reports[0]["cookie"] if arrived else None


def run_plain(exe: Path, user_data: Path) -> str | None:
    """Opens `user_data` with the engine alone (no control channel, so no data key)."""
    pages = Pages({"/": GET})
    session = Session(exe, PLAIN_ARGS, profile=user_data)
    try:
        session.start(pages.url("/"))
        arrived = pages.wait(1, 60)
    finally:
        session.stop(keep_profile=True)
        pages.close()
    return pages.reports[0]["cookie"] if arrived else None


def stored_tag(user_data: Path) -> str | None:
    """The tag of the stored `lzx` cookie's encrypted value."""
    copy = Path(tempfile.mkdtemp()) / "Cookies"
    shutil.copy(user_data / "Default" / "Network" / "Cookies", copy)
    with sqlite3.connect(copy) as connection:
        row = connection.execute("SELECT encrypted_value FROM cookies WHERE name = 'lzx'").fetchone()
    return bytes(row[0][:3]).decode(errors="replace") if row else None


def copy_profile(source: Path) -> Path:
    target = Path(tempfile.mkdtemp(prefix="lb-moved-")) / "user-data"
    shutil.copytree(source, target, ignore=lambda _, names: [n for n in names if n in LOCKS])
    return target


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    key, other_key, token = os.urandom(32), os.urandom(32), os.urandom(6).hex()
    original = Path(tempfile.mkdtemp(prefix="lb-original-")) / "user-data"
    route = Route()
    try:
        result = {"set": run_context(args.exe, route, original, key, SET, token)}
        result["stored_tag"] = stored_tag(original)
        result["moved_same_key"] = run_context(args.exe, route, copy_profile(original), key, GET, "")
        result["moved_no_key"] = run_plain(args.exe, copy_profile(original))
        result["moved_other_key"] = run_context(args.exe, route, copy_profile(original), other_key, GET, "")
    finally:
        route.close()
    expected = f"lzx={token}"
    result["passed"] = (result["set"] == expected and result["stored_tag"] == "l10"
                        and result["moved_same_key"] == expected
                        and expected not in (result["moved_no_key"] or "")
                        and expected not in (result["moved_other_key"] or ""))
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
