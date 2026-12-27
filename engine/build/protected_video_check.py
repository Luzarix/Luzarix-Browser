"""Row 17 (EME), PlayReady (WU-B2-25): a page of a Windows 11 profile gets the answers Google Chrome gives on such a
computer, a page of a Windows 10 profile none, as in Chrome. Windows' own PlayReady is never started: its process would
reach the internet past the profile's route and its requests carry keys of this computer. A license request is refused,
and Chrome's own rule for a site whose protected video failed then answers that site without PlayReady. The two sites
have names of their own: Chrome takes everything without one (127.0.0.1, localhost) for the same site.

Usage: python engine/build/protected_video_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import shutil
import sys
from pathlib import Path

import common
from engine_session import Pages, processes
from lbc_host import Host
from local_gateway import LocalRoute
from reporting_check import certificate
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROBE = common.ENGINE / "tests" / "surfaces" / "eme" / "protected_video.html"
PROFILE = "00000000-0000-4000-8000-00000000e17f"
SITES = ("shop.test", "other.test")
WINDOWS = {"10": "19045", "11": "26100"}
SYSTEM = "com.microsoft.playready.recommendation"
# Chrome's process of Windows' protection systems.
SERVICE = "media.mojom.MediaFoundationService"


def run(exe: Path, windows: str) -> dict:
    """One host with a profile on `windows`: the reports of both sites and whether Windows' PlayReady ran."""
    work = work_folder("lb-protected-video-")
    host_dir = work / "host"
    host_dir.mkdir()
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    model["device"]["os"].update(version=windows, build=WINDOWS[windows])
    tls, key = certificate(work)
    pages = Pages({"/": PROBE.read_bytes()}, tls=tls)
    route = LocalRoute({name: {443: pages.server.server_port} for name in SITES})
    host = Host(exe, host_dir, ["--luzarix-window=offscreen", f"--ignore-certificate-errors-spki-list={key}"], route=route)
    try:
        host.start()
        host.open(PROFILE, model, work / "user-data", [f"https://{SITES[0]}/"], restore_session=False)
        pages.wait(2, 60)
        seen = {key: value for report in pages.reports for key, value in report.items()}
        started = [process for process in processes(work.name) if SERVICE in str(process)]
        return {**seen, "service_processes": len(started), "processes": len(processes(work.name))}
    finally:
        host.stop()
        route.close()
        pages.close()
        shutil.rmtree(work, ignore_errors=True)


def verdict(eleven: dict, ten: dict) -> dict[str, bool]:
    made = eleven.get("made", {})
    return {
        "Windows 11 offers PlayReady": eleven.get("first") == "granted" and eleven.get("name") == SYSTEM,
        "it needs an identifier, state and temporary sessions": eleven.get("configuration")
        == ["required", "required", "temporary"] and not eleven.get("anonymous") and not eleven.get("persistent"),
        # HEVC is decoded by the card only: without one Chrome has neither the plain nor the protected kind.
        "its codecs are Chrome's": eleven.get("video")
        == {"avc": True, "hevc": eleven.get("plain_hevc"), "vp9": False, "av1": False}
        and eleven.get("audio") == {"aac": True, "opus": False, "unprotected": False} and eleven.get("cbcs") is False,
        "its names are Chrome's": eleven.get("systems") == {
            "com.microsoft.playready": False, "com.microsoft.playready.hardware": False,
            f"{SYSTEM}.3000": True, f"{SYSTEM}.2000": False},
        "the keys take the time of a starting process": 1000 < made.get("milliseconds", 0) < 6000,
        "a license request is refused": made.get("request") == "InvalidStateError",
        "the site is then answered without it": eleven.get("again") == "NotSupportedError",
        "another site still gets it": eleven.get("other") == "granted",
        "Windows 10 offers none": ten.get("first") == "NotSupportedError" and ten.get("other") == "NotSupportedError",
        "Windows' PlayReady never started": all(
            seen.get("processes", 0) > 0 and seen.get("service_processes") == 0 for seen in (eleven, ten)),
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    seen = {windows: run(exe, windows) for windows in ("11", "10")}
    checks = verdict(seen["11"], seen["10"])
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    report = {"checks": checks, "windows": seen}
    (args.out / "protected_video.json").write_text(json.dumps(report, indent=1), encoding="utf-8")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
