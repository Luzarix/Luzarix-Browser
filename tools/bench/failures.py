"""What profiles survive (docs/development/performance.md, Failures): each case breaks something under a running or a stopped
profile and checks that the profile works again with its data.

Usage: python tools/bench/failures.py --out <folder> --hidden <log> --lbd <lbd> --engine-exe <chrome>
                                      [--only tab,proxy] [--cycles 20]
Writes `failures.json`; exit code 1 when a case did not end as it should.
"""

from __future__ import annotations

import json
import sys
import time

import options
from cases import WANTED, Case
from pages import Site


def run(settings, action) -> dict:
    begun = time.monotonic()
    with Site() as site:
        case = None
        try:
            case = Case(settings, site)
            seen = action(case)
        except Exception as error:  # noqa: BLE001 (the other cases go on)
            seen = {"broke off": f"{type(error).__name__}: {error}"}
        finally:
            if case:
                case.close()
    result = {"seen": seen, "ok": seen == WANTED[action], "seconds": round(time.monotonic() - begun),
              "recovery_seconds": round(case.recovery, 1) if case else None}
    print(action.__name__, json.dumps(result), flush=True)
    return result


def extra(parser) -> None:
    names = [action.__name__ for action in WANTED]
    parser.add_argument("--only", type=lambda text: text.split(","), default=names, help=", ".join(names))
    parser.add_argument("--cycles", type=int, default=20)


def main() -> int:
    settings = options.read(__file__, __doc__, extra)
    results = {action.__name__: run(settings, action) for action in WANTED if action.__name__ in settings.only}
    (settings.out / "failures.json").write_text(json.dumps(results, indent=1), encoding="utf-8", newline="\n")
    faults = [name for name, result in results.items() if not result["ok"]]
    print("failed:" if faults else "every case ended as it should", ", ".join(faults))
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
