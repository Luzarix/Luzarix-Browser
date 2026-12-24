"""The options the bench and the long run share."""

from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "detection"))
import browser_info  # noqa: E402
import quiet  # noqa: E402

PIPE = r"\\.\pipe\luzarix-bench"


def read(script: str, about: str, extra=lambda parser: None) -> SimpleNamespace:
    parser = argparse.ArgumentParser(description=about.splitlines()[0])
    parser.add_argument("--out", type=Path, required=True, help="output folder")
    parser.add_argument("--lbd", type=Path, required=True, help="the service executable")
    parser.add_argument("--engine-exe", type=Path, required=True, dest="exe", help="the engine's chrome.exe")
    parser.add_argument("--data-dir", type=Path, help="data folder of the run's own service (default: <out>/data)")
    parser.add_argument("--pipe", default=PIPE)
    parser.add_argument("--widevine-seconds", type=float, default=180)
    parser.add_argument("--before", type=Path, help="an earlier bench.json to compare with")
    parser.add_argument("--hidden", metavar="LOG", type=Path, help="run on a hidden desktop, output to LOG")
    extra(parser)
    args = parser.parse_args()
    if not quiet.on_hidden_desktop():
        if not args.hidden:
            raise SystemExit("not on a hidden desktop: give --hidden <log file>")
        args.hidden.resolve().parent.mkdir(parents=True, exist_ok=True)
        sys.exit(quiet.run(str(args.hidden), [sys.executable, os.path.abspath(script), *sys.argv[1:]]))
    args.out.mkdir(parents=True, exist_ok=True)
    args.version = browser_info.browser_version(args.exe)
    args.data_dir = args.data_dir or args.out / "data"
    return SimpleNamespace(**vars(args))
