"""The surface report of one device model: per row of docs/reference/surfaces.md what the model claims, what every context saw,
the verdict of the row's checks and why a value differs. Written as report.json and report.html."""

from __future__ import annotations

import json
from pathlib import Path

from report_claims import NATIVE, claims
from report_html import render
from report_rows import COVERAGE, Row, rows
from surfaces_run import CONTEXTS, results

# Checks that belong to no row of the register: (name, title of their section).
GENERAL = [("harness", "Delivery of the model and of every context's report"),
           ("integrity", "No visible trace: native functions, descriptors, prototypes (lie detectors)")]


def seen_value(run_: dict, context: str, probe: str, extra: dict):
    if probe in extra:
        return extra[probe] if context == "main" else None
    if probe == "scaling":
        return run_["reports"].get("scaling", {}).get("results") if context == "main" else None
    value = results(run_, context).get(probe)
    if probe == "canvas" and isinstance(value, dict):
        return {kind: {k: v for k, v in part.items() if k not in ("pixels", "png")} if isinstance(part, dict) else part
                for kind, part in value.items()}
    return value


def contexts_of(run_: dict, probes: tuple[str, ...], extra: dict) -> dict:
    """What each context's probes reported; a context a surface does not exist in is left out."""
    seen = {}
    for context in CONTEXTS:
        values = {probe: seen_value(run_, context, probe, extra) for probe in probes}
        values = {probe: value for probe, value in values.items() if value is not None}
        if values:
            seen[context] = values[probes[0]] if list(values) == [probes[0]] else values
    return seen


def verdict_of(name: str, checks: list[dict], native: set[str]) -> tuple[str, str]:
    """The verdict of a row and, when nothing was judged, why."""
    coverage = COVERAGE.get(name)
    failed = [c for c in checks if not c["ok"]]
    if failed:
        return "fail", ""
    if name in native:
        return "left native", "The profile turns this surface off (diagnostics.disabled_surfaces)."
    if checks:
        return "pass", ""
    if coverage and coverage.unseen:
        return "not visible to a page", coverage.unseen
    if coverage and coverage.elsewhere:
        return "checked elsewhere", coverage.elsewhere
    if coverage and coverage.checks:
        named = ", ".join(coverage.checks)
        return "checked elsewhere", f"Not part of this report: covered by the engine check(s) {named}."
    return "not checked", "No probe and no check judged this row in this run."


def row_report(row: Row, checks: list[dict], claimed: dict, run_: dict, extra: dict, native: set[str]) -> dict:
    verdict, reason = verdict_of(row.name, checks, native)
    coverage = COVERAGE.get(row.name)
    return {"number": row.number, "name": row.name, "reports": row.reports,
            "claim": claimed.get(row.name, NATIVE), "contexts": contexts_of(run_, coverage.probes, extra)
            if coverage and coverage.probes else {}, "verdict": verdict, "reason": reason,
            "passed": sum(c["ok"] for c in checks), "failed": [c for c in checks if not c["ok"]]}


def build(model: dict, exp: dict, run_: dict, checks: list[dict], extra: dict, about: dict) -> dict:
    """`run_`: the run with the model; `extra`: results of the pages outside the bundle (geolocation)."""
    claimed, native = claims(model, exp), set(model.get("disabled_surfaces") or [])
    by_row: dict[str, list[dict]] = {}
    for check in checks:
        by_row.setdefault(check.get("surface", "harness"), []).append(check)
    report_rows = [row_report(row, by_row.get(row.name, []), claimed, run_, extra, native) for row in rows()]
    for number, (name, title) in enumerate(GENERAL):
        report_rows.append(row_report(Row(0, name, title), by_row.get(name, []), claimed, run_,
                                      extra, native) | {"number": None})
    counts: dict[str, int] = {}
    for row in report_rows:
        counts[row["verdict"]] = counts.get(row["verdict"], 0) + 1
    return {"about": about, "summary": {"rows": counts, "checks_passed": sum(c["ok"] for c in checks),
                                        "checks_failed": sum(not c["ok"] for c in checks)},
            "rows": report_rows}


def write(report: dict, out: Path) -> None:
    out.mkdir(parents=True, exist_ok=True)
    (out / "report.json").write_text(json.dumps(report, indent=1), encoding="utf-8")
    (out / "report.html").write_text(render(report), encoding="utf-8")


def failed_rows(report: dict) -> list[str]:
    return [row["name"] for row in report["rows"] if row["verdict"] == "fail"]
