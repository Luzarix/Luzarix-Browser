"""Memory and start time of profiles in the two process models (spike A-04), measured on a built engine offscreen:
`isolated` — one browser process per profile (own user data folder each); `pooled` — profiles of one user data
folder (`--profile-directory`), every later start handed over to the running browser process. Each profile opens a
page served from memory; memory is the private working set of every process of the group.

Usage: python engine/build/process_model.py --out <file.json> [--exe <chrome.exe>] [--profiles 5] [--page blank|typical]
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from pathlib import Path

import common
from engine_session import Pages, Session

BLANK = b"<!doctype html><title>blank</title><script>fetch('/report',{method:'POST',body:JSON.stringify({p:location.search})})</script>"
# A stand-in for a typical site: a few thousand elements, styles, a canvas and a running script.
TYPICAL = (b"<!doctype html><title>typical</title><style>.c{display:inline-block;margin:2px;padding:4px;"
           b"border:1px solid #ccc;border-radius:4px;font:13px Arial}</style><canvas id=k width=600 height=300>"
           b"</canvas><div id=d></div><script>const d=document.getElementById('d');for(let i=0;i<3000;i++){"
           b"const e=document.createElement('span');e.className='c';e.textContent='item '+i;d.appendChild(e)}"
           b"const g=document.getElementById('k').getContext('2d');let n=0;setInterval(()=>{g.fillStyle="
           b"'hsl('+(n++%360)+',60%,50%)';g.fillRect(n%600,0,4,300)},50);window.data=new Array(200000).fill(0)"
           b".map((_,i)=>({i,s:'v'+i}));fetch('/report',{method:'POST',body:JSON.stringify({p:location.search})})"
           b"</script>")
ARGS = ["--luzarix-window=offscreen", "--window-size=1280,800", "--screen-info={0,0 1920x1080 workAreaBottom=48}"]
SETTLE_SECONDS = 8


def private_working_sets(pids: set[int]) -> int:
    """Sum of the private working sets (bytes) of `pids`."""
    script = ("Get-CimInstance Win32_PerfRawData_PerfProc_Process | Select-Object IDProcess, WorkingSetPrivate | "
              "ConvertTo-Json -Compress")
    rows = json.loads(subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True,
                                     text=True).stdout)
    return sum(int(r["WorkingSetPrivate"]) for r in rows if r["IDProcess"] in pids)


def isolated(exe: Path, count: int, pages: Pages) -> dict:
    sessions, starts = [], []
    try:
        for index in range(count):
            session = Session(exe, ARGS)
            began = time.monotonic()
            session.start(pages.url(f"/?p={index}"))
            pages.wait(index + 1, 60)
            starts.append(round(time.monotonic() - began, 2))
            sessions.append(session)
        time.sleep(SETTLE_SECONDS)
        per_profile = [private_working_sets(s.pids()) for s in sessions]
        processes = [len(s.pids()) for s in sessions]
    finally:
        for session in sessions:
            session.stop()
    return {"start_seconds": starts, "mb_per_profile": [round(b / 2**20) for b in per_profile],
            "processes_per_profile": processes}


def pooled(exe: Path, count: int, pages: Pages) -> dict:
    host = Session(exe, ARGS)
    starts, totals = [], []
    try:
        for index in range(count):
            began = time.monotonic()
            command_args = [*ARGS, f"--profile-directory=P{index}"]
            if index == 0:
                host.args = command_args
                host.start(pages.url(f"/?p={index}"))
            else:
                subprocess.Popen([str(exe), f"--user-data-dir={host.profile}", *command_args,
                                  pages.url(f"/?p={index}")], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            pages.wait(index + 1, 60)
            starts.append(round(time.monotonic() - began, 2))
            time.sleep(SETTLE_SECONDS)
            totals.append(private_working_sets(host.pids()))
        processes = len(host.pids())
    finally:
        host.stop()
    marginal = [(totals[i] - totals[i - 1]) / 2**20 for i in range(1, len(totals))]
    return {"start_seconds": starts, "total_mb": [round(t / 2**20) for t in totals],
            "mb_per_added_profile": [round(m) for m in marginal], "processes": processes}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--profiles", type=int, default=5)
    parser.add_argument("--page", choices=["blank", "typical"], default="blank")
    args = parser.parse_args(argv)
    page = BLANK if args.page == "blank" else TYPICAL
    result = {"page": args.page, "profiles": args.profiles}
    for name, measure in (("isolated", isolated), ("pooled", pooled)):
        pages = Pages({"/": page})
        try:
            result[name] = measure(args.exe, args.profiles, pages)
        finally:
            pages.close()
    args.out.write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
