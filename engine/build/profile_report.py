"""The full surface report of one profile: report.json and report.html, one section per row of docs/reference/surfaces.md.

The profile is a file (the engine's device model, the answer of `lbctl profiles get` or `lbctl fingerprint generate`,
a profile.json), a profile of a running lbd (`--profile <id>`), or a fingerprint that lbd generates for this computer
and nobody keeps (`--generate`). The engine runs offscreen on fresh profiles of its own: the profile's data is not
touched. The contexts go through the gateway example (`LB_GATEWAY_DIRECT` names a built one, else cargo runs it).

Usage: python engine/build/profile_report.py (--model <file> | --profile <id> | --generate) --out <folder>
                                             [--exe <chrome.exe>] [--endpoint <lbd endpoint>]
Exit code: 0 every judged row passed, 1 a row failed, 2 the profile could not be read.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import common
import surfaces_report
from profile_model import model_of
from surfaces_profile import judge

CLIENT_NAME = "surface-report/1"


def from_service(profile: str | None, endpoint: str | None) -> dict:
    """`profiles.get` of `profile`, or a generated fingerprint like this computer."""
    sys.path.insert(0, str(common.ENGINE.parent / "clients" / "python"))
    from luzarix_browser import Client  # noqa: PLC0415

    client = Client.connect(CLIENT_NAME, start_service=False, endpoint=endpoint)
    try:
        if profile:
            return client.call("profiles.get", {"profile": profile}, timeout=60)
        return client.call("fingerprint.generate", {"like_host": True}, timeout=60)
    finally:
        client.close()


def document_of(args: argparse.Namespace) -> tuple[str, dict]:
    """Where the profile came from, and its document."""
    if args.model:
        return args.model.name, json.loads(args.model.read_text(encoding="utf-8-sig"))
    source = f"profile {args.profile}" if args.profile else "a fingerprint generated for this computer"
    return source, from_service(args.profile, args.endpoint)


def arguments(argv: list[str] | None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--model", type=Path, help="a device model, profile or generated fingerprint (JSON)")
    source.add_argument("--profile", help="the id of a profile of a running lbd")
    source.add_argument("--generate", action="store_true", help="a fingerprint of a running lbd, kept nowhere")
    parser.add_argument("--endpoint", help="the lbd to ask (default: the user's)")
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = arguments(argv)
    try:
        source, document = document_of(args)
        model = model_of(document)
    except Exception as error:  # noqa: BLE001 — whatever is wrong with the source, say it and stop
        print(f"the profile could not be read: {error}", file=sys.stderr)
        return 2
    judged = judge(args.exe or common.dev_exe(), model)
    about = {"profile": source, "system": f'{model["device"]["os"]["name"]} {model["device"]["os"]["version"]}',
             "GPU": model["gpu"].get("unmasked_renderer"), "engine version": common.Pins.read().chromium}
    report = surfaces_report.build(model, judged["exp"], judged["mine"], judged["checks"], judged["extra"], about)
    surfaces_report.write(report, args.out)
    failed = surfaces_report.failed_rows(report)
    print(json.dumps({**report["summary"], "failed_rows": failed, "report": str(args.out / "report.html")}, indent=1))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
