"""Runs the detection-site check: one fresh profile of the engine through the sites, the same sites in Chrome for
Testing as the control, and a Markdown report of what differs. See README.md.

Usage: python tools/detection/check.py {engine,control,report,all,sites} [options]
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path
from types import SimpleNamespace

import browser_info
import sites as site_list

DEFAULT_PIPE = r"\\.\pipe\luzarix-detection-check"
DEFAULT_WINDOW_SIZE = "1366,768"


def env_default(*names: str) -> str | None:
    """The first of the environment variables `names` that is set."""
    return next((os.environ[name] for name in names if os.environ.get(name)), None)


def default_data_dir() -> str:
    base = os.environ.get("LOCALAPPDATA") or os.environ.get("XDG_CACHE_HOME") or str(Path.home() / ".cache")
    return str(Path(base) / "luzarix-detection-check")


def without_option(argv: list[str], option: str) -> list[str]:
    """`argv` without `option <value>` / `option=<value>`."""
    out, skip = [], False
    for item in argv:
        if skip:
            skip = False
        elif item == option:
            skip = True
        elif not item.startswith(option + "="):
            out.append(item)
    return out


def add_common(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--out", required=True, type=Path, help="output folder (engine/, control/, report.md)")
    parser.add_argument("--sites", help="comma separated site names (default: all; see the `sites` command)")
    parser.add_argument("--settle-factor", type=float, default=1.0, help="multiplies every site's settle time")
    parser.add_argument("--allow-visible", action="store_true",
                        help="run on the visible desktop (by default the tool refuses: browsers must stay hidden)")
    parser.add_argument("--hidden", metavar="LOG", help="run this command again on a hidden desktop, output to LOG")


def add_engine(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--lbd", default=env_default("LB_DETECTION_LBD", "LB_LBD"), help="the service executable")
    parser.add_argument("--engine-exe", default=env_default("LB_DETECTION_ENGINE_EXE"), help="the engine's chrome.exe")
    parser.add_argument("--engine-version", default=env_default("LB_DETECTION_ENGINE_VERSION"),
                        help="default: the <version>.manifest next to the engine executable")
    parser.add_argument("--pipe", default=env_default("LB_DETECTION_PIPE") or DEFAULT_PIPE,
                        help="endpoint of the check's own service (never the one a person uses)")
    parser.add_argument("--data-dir", default=env_default("LB_DETECTION_DATA_DIR") or default_data_dir(),
                        help="data folder of the check's own service (keeps the downloaded Widevine module)")
    parser.add_argument("--profile", type=Path,
                        help="JSON file with parameters of `profiles.create` (default: the generator's defaults)")
    parser.add_argument("--window-mode", default="offscreen")
    parser.add_argument("--widevine-seconds", type=float, default=180)


def add_control(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--control-exe", default=env_default("LB_DETECTION_CONTROL_EXE"),
                        help="chrome.exe of Chrome for Testing")
    parser.add_argument("--launches", type=Path, help="launches.h (default: the repository's)")
    parser.add_argument("--port", type=int, default=0, help="DevTools port (default: any free one)")
    parser.add_argument("--window-size", default=DEFAULT_WINDOW_SIZE)


def add_report(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--title", help="heading of the report")
    parser.add_argument("--limit", type=int, default=25, help="other differing values shown per side and site")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    for name, groups in (("engine", (add_common, add_engine)), ("control", (add_common, add_control)),
                         ("report", (add_report,)), ("all", (add_common, add_engine, add_control, add_report))):
        sub = commands.add_parser(name)
        for group in groups:
            group(sub)
        if name == "report":
            sub.add_argument("--out", required=True, type=Path)
            sub.add_argument("--engine-dir", type=Path, help="default: <out>/engine")
            sub.add_argument("--control-dir", type=Path, help="default: <out>/control")
    commands.add_parser("sites")
    return parser


def require(value, what: str, env: str) -> str:
    if not value:
        raise SystemExit(f"{what} is required (option or {env})")
    return value


def engine_settings(args) -> SimpleNamespace:
    exe = Path(require(args.engine_exe, "--engine-exe", "LB_DETECTION_ENGINE_EXE"))
    return SimpleNamespace(
        lbd=Path(require(args.lbd, "--lbd", "LB_DETECTION_LBD")), exe=exe, folder=args.out / "engine",
        version=args.engine_version or browser_info.browser_version(exe), pipe=args.pipe,
        data_dir=Path(args.data_dir), window_mode=args.window_mode, widevine_seconds=args.widevine_seconds,
        profile=json.loads(args.profile.read_text(encoding="utf-8")) if args.profile else {},
        settle_factor=args.settle_factor)


def control_settings(args) -> SimpleNamespace:
    return SimpleNamespace(
        exe=Path(require(args.control_exe, "--control-exe", "LB_DETECTION_CONTROL_EXE")), folder=args.out / "control",
        port=args.port, window_size=args.window_size, launches=args.launches, settle_factor=args.settle_factor)


def write_report(args) -> int:
    import report
    text = report.build(args.engine_dir or args.out / "engine", args.control_dir or args.out / "control",
                        args.title, args.limit)
    (args.out / "report.md").write_text(text, encoding="utf-8", newline="\n")
    print(text)
    return 0


def ensure_hidden(args, argv: list[str]) -> None:
    """Re-runs under the hidden-desktop launcher (`--hidden LOG`) or refuses to run on the visible desktop."""
    if sys.platform != "win32" or args.allow_visible:
        return
    import quiet
    if quiet.on_hidden_desktop():
        return
    if args.hidden:
        Path(args.hidden).resolve().parent.mkdir(parents=True, exist_ok=True)
        command = [sys.executable, str(Path(__file__).resolve()), *without_option(argv, "--hidden")]
        sys.exit(quiet.run(args.hidden, command))
    raise SystemExit("not on a hidden desktop: start with --hidden <log file> or through quiet.py "
                     "(--allow-visible overrides)")


def main(argv: list[str] | None = None) -> int:
    argv = sys.argv[1:] if argv is None else argv
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")  # page text is not limited to the console's code page
    args = build_parser().parse_args(argv)
    if args.command == "sites":
        print("\n".join(f"{s.name}  {s.url}  ({s.settle_seconds} s)" for s in site_list.SITES))
        return 0
    if args.command == "report":
        return write_report(args)
    chosen = site_list.select(site_list.parse_list(args.sites))
    ensure_hidden(args, argv)
    args.out.mkdir(parents=True, exist_ok=True)
    code = 0
    if args.command in ("engine", "all"):
        import engine_run
        code |= engine_run.run_engine(engine_settings(args), chosen)
    if args.command in ("control", "all"):
        import control_run
        code |= control_run.run_control(control_settings(args), chosen)
    if args.command == "all":
        args.engine_dir = args.control_dir = None
        write_report(args)
    return code


if __name__ == "__main__":
    sys.exit(main())
