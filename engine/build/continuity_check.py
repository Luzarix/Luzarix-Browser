"""WU-B2-06: a profile moved to another data folder is the same browser to a site (plan §4.6).

Both hosts run as the service starts them (ADR 0008) on a route that leads only to this computer's pages, which are the
sites `https://shop.test` and, embedded in it, `https://frame.test` (`continuity_pages.py`). Run 1 — host A opens the
profile over `lbc/1` (model, data key, `restore_session`); the start page fills Local Storage with records that `/stay`
deletes later, `/set` gives a session cookie (HttpOnly, from the server) and a persistent one, a Local Storage token,
an IndexedDB record, storage inside the frame, tells the browser to use HTTPS only and that HTTP/3 is there, and binds
the session to a key of the browser (`bound_session.py`). The databases are compacted, the continuity digest is taken,
the host shut down.
The profile's `user-data` folder is copied to another place; host B (another host folder, so another `Local State`
and another installation key) opens the copy with the same data key and no start pages.
Pass: the compaction takes the deleted records off the disk and nothing else; the session brings `/stay` back, its
request carries both cookies, the page reads its token and record and sees the model (user agent, cores, time zone,
screen) in both runs; the bound cookie, long run out, is given again for a proof of the same key; the two digests are
equal, though the second one is taken with no page of the site open; a first plain address of the site goes to HTTPS at
once; the digest knows both remembered facts and the frame's own partition; the cookies and the key of the bound session
are stored under the data key (`l10`), whether this computer has a TPM or not; tracked preferences were not reset; the
profile has no file the file map does not know.

Usage: python engine/build/continuity_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import json
import secrets
import shutil
import sqlite3
import sys
import tempfile
import time
from pathlib import Path

import bound_session
import common
import file_map
from continuity_pages import FILLER_BYTES, FRAME, SHOP, Site
from lbc_host import Host
from surfaces_expect import expected

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b206"
SEAL = b"l10"
LOCKS = {"lockfile", "SingletonLock", "SingletonCookie", "SingletonSocket", "LOCK"}


def first_run(host: Host, site: Site) -> dict:
    """Fills, sets, compacts; the bound cookie runs out before the profile moves."""
    site.wait(1)
    host.call("contexts.flush", {"profile": PROFILE})
    page = host.wait_event("page.created", 30)["page"]["id"]
    host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": f"{SHOP}/set", "wait": "load"})
    site.wait(2)
    bound_after = site.wait_bound()
    time.sleep(bound_session.SECONDS)
    host.call("contexts.flush", {"profile": PROFILE})
    return {"compacted": host.call("contexts.compact", {"profile": PROFILE}), "bound": len(site.bound.cookies),
            "bound after": bound_after}


def moved_run(host: Host, site: Site) -> dict:
    """The restored tab reports; then the site is asked for without HTTPS, and its page closed."""
    site.wait(3)
    page = host.wait_event("page.created", 30)["page"]["id"]
    host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": f"{SHOP}/again".replace("https", "http"),
                                 "wait": "load"})
    host.call("pages.open", {"profile": PROFILE, "url": "about:blank"})
    host.call("pages.close", {"profile": PROFILE, "page": page})
    time.sleep(1)
    return {}


def run(exe: Path, host_dir: Path, opening: tuple[Path, bytes, list[str]], site: Site, work) -> dict:
    """One host run: opens the context (its folder, key and start pages), does `work`, takes the digest, closes."""
    user_data, key, urls = opening
    host = Host(exe, host_dir, args=["--luzarix-window=offscreen", site.trusted], route=site.route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), user_data, urls, data_key=key)
        seen = work(host, site)
        seen["digest"] = host.call("contexts.digest", {"profile": PROFILE})
        host.call("contexts.close", {"profile": PROFILE, "flush": True})
        return seen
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


def stored(user_data: Path, database: str, question: str) -> list[bytes]:
    """The first column of every row that `question` finds in a database of the profile's network folder."""
    folder = Path(tempfile.mkdtemp())
    for part in (user_data / "Default" / "Network").glob(f"{database}*"):
        shutil.copy(part, folder)
    try:
        with contextlib.closing(sqlite3.connect(folder / database)) as connection:
            return [bytes(row[0]) for row in connection.execute(question)]
    except sqlite3.OperationalError:
        return []
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def under_the_data_key(user_data: Path) -> dict[str, bool]:
    """The first bytes of a value say who sealed it; a session's key is one field of its record."""
    cookies = stored(user_data, "Cookies", "SELECT encrypted_value FROM cookies")
    sessions = stored(user_data, "Device Bound Sessions", "SELECT proto FROM dbsc_session_tbl")
    return {"cookies under the data key": {value[:3] for value in cookies} == {SEAL},
            "the session's key under the data key": bool(sessions) and all(SEAL in record for record in sessions)}


def preferences_reset(user_data: Path) -> bool:
    preferences = json.loads((user_data / "Default" / "Preferences").read_text(encoding="utf-8"))
    return "preference_reset_time" in preferences.get("prefs", {})


def lasting(digest: dict) -> dict:
    """The digest without what a visit changes by itself: the connections, the bound cookie of a few seconds."""
    kept = [cookie for cookie in digest.get("cookies", []) if cookie["name"] != "bound"]
    return {**{name: value for name, value in digest.items() if name != "connections"}, "cookies": kept}


def judged(first: dict, moved: dict, site: Site, user_data: Path) -> dict[str, bool]:
    """Every rule of the check and whether it holds. The facts about connections reach the profile's files a little
    after the visit, so the first digest may miss some; the second one, after a whole run, may not."""
    before, after = first["digest"], moved["digest"]
    facts, moved_facts = before.get("connections", []), after.get("connections", [])
    opened, restored = site.pages.reports[1], site.pages.reports[2]
    stays = [r["headers"].get("cookie", "") for r in site.pages.requests if r["path"] == "/stay"]
    renewed = site.bound.cookies[max(first["bound"], 1):]
    unpartitioned = hashlib.sha256(f"ls:{FRAME}\n".encode()).hexdigest()
    size = first["compacted"]
    return {"the deleted records left the disk":
            size["before_bytes"] > FILLER_BYTES > size["after_bytes"] * 4 and size["after_bytes"] > 0,
            "session restored /stay": len(stays) >= 2,
            "both cookies sent": all(c in stays[-1] for c in ("sid=s1", "keep=k1")),
            "the bound session renewed with its key": not site.bound.refused
            and any(f"bound={cookie}" in stays[-1] for cookie in renewed),
            "local storage": restored.get("token") == "t1", "indexeddb": restored.get("idb") == "r1",
            "digests equal": lasting(before) == lasting(after),
            "remembered connections moved": all(fact in moved_facts for fact in facts)
            and {fact["kind"] for fact in moved_facts} == {"strict_transport", "alternative_service"},
            "HTTPS at once": not site.plain.requests and any(r["path"] == "/again" for r in site.pages.requests),
            "the frame's storage is a partition of its own":
            after["storage"].get(FRAME, {}).get("keys") not in (None, unpartitioned),
            **under_the_data_key(user_data),
            "preferences kept": not preferences_reset(user_data),
            "no file outside the map": not file_map.unmapped(user_data),
            "model in the page": model_seen(opened) and model_seen(restored)}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="lb-continuity-"))
    first, moved = work / "a" / "user-data", work / "b" / "user-data"
    key, site = secrets.token_bytes(32), Site(work)
    try:
        seen = [run(args.exe, work / "host-a", (first, key, [f"{SHOP}/fill"]), site, first_run)]
        shutil.copytree(first, moved, ignore=lambda _, names: [n for n in names if n in LOCKS])
        seen.append(run(args.exe, work / "host-b", (moved, key, []), site, moved_run))
        checks = judged(*seen, site, moved)
    finally:
        site.close()
    result = {"checks": checks, "runs": seen, "reports": site.pages.reports, "names": sorted(set(site.route.names)),
              "bound": {"given": len(site.bound.cookies), "refused": site.bound.refused},
              "asked": {"https": [r["path"] for r in site.pages.requests], "http": [r["path"] for r in site.plain.requests]},
              "outside the map": file_map.unmapped(moved)}
    (args.out / "continuity.json").write_text(json.dumps(result, indent=1), encoding="utf-8")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    shutil.rmtree(work, ignore_errors=True)
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
