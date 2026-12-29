"""Row 17 (EME): the engine registers the Widevine CDM the service places in a host's own folder
(`<host user data>/WidevineCdm/<version>/`) without its component updater, and a host without one has none. The CDM
is fetched from Google as the service fetches it (`widevine_fetch.py`) unless `--cdm` names a folder of versions.

With the CDM, a page's first request already gets `com.widevine.alpha` with the requested video, the software
robustness levels are granted and the CDM answers a Widevine PSSH as in Chrome: its first message only asks for the
server's certificate (without a look at the program that runs it, the CDM would write a whole licence request with its
client identification readable; genuine Chrome 159 with `CdmHostVerification` off does the same). The licence request
that follows the certificate comes to a page once a media element has the keys and something to play, not before
(ADR 0026; the certificate is the one of Google's public test service). Without the CDM Widevine is refused as Chrome
refuses it before its component arrives (`NotSupportedError`); Clear Key works in both.

Usage: python engine/build/widevine_check.py --out <folder> [--exe <chrome.exe>] [--cdm <folder>]
"""

from __future__ import annotations

import argparse
import json
import shutil
import sys
import urllib.request
from pathlib import Path

import common
import widevine_fetch
from engine_session import Pages
from lbc_host import Host, Route
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROBE = common.ENGINE / "tests" / "surfaces" / "eme" / "probe.html"
PROFILE = "00000000-0000-4000-8000-00000000e17e"
CERTIFICATE_REQUEST = 2  # bytes of a SignedMessage of the type SERVICE_CERTIFICATE_REQUEST and nothing else
LICENCE_REQUEST = [8, 1]  # how a SignedMessage of the type LICENSE_REQUEST begins
TEST_SERVICE = "https://cwip-shaka-proxy.appspot.com/no_auth"  # Google's public test server for Widevine


def certificate() -> bytes:
    """The certificate message a licence server answers the first message with."""
    return urllib.request.urlopen(urllib.request.Request(TEST_SERVICE, data=b"\x08\x04"), timeout=60).read()


def run(exe: Path, cdm: Path | None, answer: bytes) -> dict | None:
    """One host (with the CDM placed in its folder, or none): the probe page's report."""
    work = work_folder("lb-widevine-")
    host_dir = work / "host"
    host_dir.mkdir()
    if cdm:
        shutil.copytree(cdm, host_dir / "WidevineCdm" / cdm.name)
    pages = Pages({"/": PROBE.read_bytes(), "/certificate": answer})
    route = Route()
    host = Host(exe, host_dir, route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, work / "user-data", [pages.url("/")], restore_session=False)
        return pages.reports[0] if pages.wait(1, 60) else None
    finally:
        host.stop()
        route.close()
        pages.close()
        shutil.rmtree(work, ignore_errors=True)


def verdict(with_cdm: dict | None, without: dict | None) -> dict[str, bool]:
    with_cdm, without = with_cdm or {}, without or {}
    widevine = with_cdm.get("widevine", {})
    request = with_cdm.get("request") or {}
    licence = with_cdm.get("licence") or {}
    messages = licence.get("messages") or []
    return {
        "a page with the CDM reported": bool(with_cdm),
        "the first request of the first page gets Widevine": with_cdm.get("early", {}).get("ok") is True,
        "Widevine is granted with the requested video": widevine.get("ok") is True
        and widevine.get("system") == "com.widevine.alpha" and widevine.get("video") == 1,
        "software robustness is granted": with_cdm.get("robust", {}).get("ok") is True,
        "the first message is Chrome's: a certificate request": request.get("type") == "license-request"
        and request.get("bytes") == CERTIFICATE_REQUEST,
        "a page that plays nothing gets no licence request": licence.get("alone") == 1,
        "an element with the keys and a source gets it": len(messages) == 2 and messages[1][3] == LICENCE_REQUEST,
        "a page without the CDM reported": bool(without),
        "without the CDM Widevine is refused as in Chrome":
            without.get("widevine", {}).get("error") == "NotSupportedError",
        "Clear Key works with and without the CDM": with_cdm.get("clearkey", {}).get("ok") is True
        and without.get("clearkey", {}).get("ok") is True,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--cdm", type=Path, help="a folder of CDM versions (default: fetched into <out>/cdm)")
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    cdm = widevine_fetch.installed(args.cdm) if args.cdm else None
    cdm = cdm or widevine_fetch.fetch(args.out / "cdm", widevine_fetch.chrome_version(args.exe))
    answer = certificate()
    with_cdm = run(args.exe, cdm, answer)
    without = run(args.exe, None, answer)
    checks = verdict(with_cdm, without)
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    report = {"checks": checks, "cdm": cdm.name, "with_cdm": with_cdm, "without": without}
    (args.out / "widevine.json").write_text(json.dumps(report, indent=1), encoding="utf-8")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
