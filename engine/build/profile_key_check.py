"""The profile's data key (spike A-04, plan §4.6): a profile run with a key stores a cookie; its folder is copied to
other places and opened with the same key, without a key and with another key. Only the same key may read the cookie,
and the stored value must carry the data key's tag (`l10`), not Chrome's DPAPI (`v10`) or app-bound (`v20`) tags.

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
import time
from pathlib import Path

import common
from engine_session import Pages, Session

# --do-not-de-elevate: from an elevated shell Chrome relaunches itself through the shell, losing the environment.
ARGS = ["--luzarix-window=offscreen", "--window-size=1280,800", "--screen-info={0,0 1920x1080 workAreaBottom=48}",
        "--do-not-de-elevate"]
SET = (b"<!doctype html><script>document.cookie='lzx='+location.search.slice(1)+';max-age=86400;path=/';"
       b"fetch('/report',{method:'POST',body:JSON.stringify({cookie:document.cookie})})</script>")
GET = b"<!doctype html><script>fetch('/report',{method:'POST',body:JSON.stringify({cookie:document.cookie})})</script>"
# The cookie store commits every 30 s: the first run lives past one commit before it ends.
COMMIT_WAIT = 35
LOCKS = {"lockfile", "SingletonLock", "SingletonCookie", "SingletonSocket"}


def run(exe: Path, folder: Path, page: bytes, query: str, key: str | None, wait: float = 0) -> str | None:
    """Opens `folder` with `key`; returns the cookie string the page saw (None: no report)."""
    pages = Pages({"/": page})
    session = Session(exe, ARGS, profile=folder, env={"LUZARIX_DATA_KEY": key} if key else None)
    try:
        session.start(pages.url(f"/?{query}"))
        arrived = pages.wait(1, 60)
        time.sleep(wait)
    finally:
        session.stop(keep_profile=True)
        pages.close()
    return pages.reports[0]["cookie"] if arrived else None


def stored_tag(folder: Path) -> str | None:
    """The tag of the stored `lzx` cookie's encrypted value."""
    database = folder / "Default" / "Network" / "Cookies"
    copy = Path(tempfile.mkdtemp()) / "Cookies"
    shutil.copy(database, copy)
    with sqlite3.connect(copy) as connection:
        row = connection.execute("SELECT encrypted_value FROM cookies WHERE name = 'lzx'").fetchone()
    return bytes(row[0][:3]).decode(errors="replace") if row else None


def copy_profile(source: Path) -> Path:
    target = Path(tempfile.mkdtemp(prefix="lb-moved-")) / "user-data"
    shutil.copytree(source, target, ignore=lambda _, names: [n for n in names if n in LOCKS])
    return target


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    key, other_key, token = os.urandom(32).hex(), os.urandom(32).hex(), os.urandom(6).hex()
    original = Path(tempfile.mkdtemp(prefix="lb-original-"))
    result = {"set": run(args.exe, original, SET, token, key, wait=COMMIT_WAIT)}
    result["stored_tag"] = stored_tag(original)
    expected = f"lzx={token}"
    for name, profile_key in (("moved_same_key", key), ("moved_no_key", None), ("moved_other_key", other_key)):
        result[name] = run(args.exe, copy_profile(original), GET, "", profile_key)
    result["passed"] = (result["stored_tag"] == "l10" and result["moved_same_key"] == expected
                        and expected not in (result["moved_no_key"] or "")
                        and expected not in (result["moved_other_key"] or ""))
    args.out.write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
