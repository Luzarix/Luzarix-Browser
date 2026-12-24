"""What lie detectors read (probes `lies` and `integrity`) and the timers (row 31): with a model everything is what the
same engine shows without one, in every context."""

from __future__ import annotations

from surfaces_run import CONTEXTS, results

# Differences listed per failed check.
SHOWN = 20


def differences(stock: dict, mine: dict) -> dict:
    """Key -> [without a model, with it] of the entries that differ."""
    keys = [key for key in sorted(set(stock) | set(mine)) if stock.get(key) != mine.get(key)]
    return {key: [stock.get(key), mine.get(key)] for key in keys[:SHOWN]}


def check_lies(checks, label: str, stock: dict, model_run: dict) -> None:
    checks.surface = "integrity"
    for context in CONTEXTS:
        base, mine = results(stock, context).get("lies"), results(model_run, context).get("lies")
        complete = isinstance(base, dict) and isinstance(mine, dict) and "error" not in mine
        checks.expect(f"{label}: {context} lie detectors see what they see without a model",
                      complete and base == mine, differences(base, mine) if complete else [base, mine])
        checks.expect(f"{label}: {context} a frame of the page answers as the page",
                      complete and mine.get("frame mismatch") == "", (mine or {}).get("frame mismatch"))


def check_timers(checks, label: str, stock: dict, model_run: dict) -> None:
    checks.surface = "timers"
    for context in CONTEXTS:
        base, mine = results(stock, context).get("timers"), results(model_run, context).get("timers")
        complete = isinstance(base, dict) and isinstance(mine, dict) and "error" not in mine
        checks.expect(f"{label}: {context} timers as without a model", complete and mine == base,
                      differences(base, mine) if complete else [base, mine])
