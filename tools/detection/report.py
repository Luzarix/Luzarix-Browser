"""The Markdown report of a check: one engine run against one Chrome for Testing run, per site. The summary table can be
pasted into a results table; the sections below it give every differing value."""

from __future__ import annotations

from pathlib import Path

import compare
import rundata
import sites


def cell(text: str) -> str:
    return text.replace("|", "\\|").replace("\n", " ")


def facts_text(rows: list[compare.FactRow], side: str) -> str:
    return "; ".join(f"{row.label} {getattr(row, side)}" for row in rows if getattr(row, side) is not None)


def summary_cells(result: compare.SiteResult) -> tuple[str, str]:
    """The engine and control cells of the summary row: the engine's facts, the control's where they differ."""
    if not result.compared:
        return f"{result.engine_status}", f"{result.control_status}"
    found = [row for row in result.rows if row.found]
    engine = facts_text(found, "engine") or "no facts read"
    if not result.differing:
        return engine, "the same" if found else "no facts read"
    return engine, f"{facts_text(result.differing, 'control') or 'not found'} (the other facts the same)"


def summary_table(results: list[compare.SiteResult], control_name: str) -> list[str]:
    lines = [f"| Site | Engine | {control_name} | Verdict |", "|---|---|---|---|"]
    for result in results:
        engine, control = summary_cells(result)
        lines.append(f"| {result.site} | {cell(engine)} | {cell(control)} | {result.verdict} |")
    return lines


def detail(result: compare.SiteResult, control_name: str) -> list[str]:
    lines = [f"### {result.site}", ""]
    if not result.compared:
        return lines + [f"Engine: {result.engine_status}. {control_name}: {result.control_status}.", ""]
    if result.differing:
        lines += [f"| Fact | Engine | {control_name} |", "|---|---|---|"]
        lines += [f"| {row.label} | {cell(row.engine or 'not found')} | {cell(row.control or 'not found')} |"
                  for row in result.differing]
        lines.append("")
    missing = [row.label for row in result.rows if not row.found]
    if missing:
        lines += [f"Not found on either page: {', '.join(missing)}.", ""]
    for label, values in (("Only on the engine's page", result.engine_only),
                          (f"Only on the {control_name} page", result.control_only)):
        if values:
            lines += [f"{label}:", ""] + [f"- `{value}`" for value in values] + [""]
    if result.more_only:
        lines += [f"({result.more_only} more values not shown.)", ""]
    return lines


def header(engine: dict, control: dict, title: str | None) -> list[str]:
    lines = [f"# {title or 'Detection sites'}", ""]
    lines.append(f"Engine {engine.get('browser', 'unknown')} ({engine.get('started', 'unknown date')}) against "
                 f"{control_name(control)} ({control.get('started', 'unknown date')}).")
    if engine.get("profile"):
        lines += ["", f"Profile: {engine['profile']}."]
    return lines + [""]


def control_name(control: dict) -> str:
    version = control.get("browser")
    return f"Chrome for Testing {version}" if version else "Chrome for Testing"


def results_of(engine_dir: Path, control_dir: Path, engine: dict, control: dict, limit: int) -> list[compare.SiteResult]:
    names = [name for name in sites.names() if name in engine.get("sites", {}) or name in control.get("sites", {})]
    names += sorted((set(engine.get("sites", {})) | set(control.get("sites", {}))) - set(names))
    results = []
    for name in names:
        engine_status = rundata.site_status(engine, engine_dir, name)
        control_status = rundata.site_status(control, control_dir, name)
        engine_lines = read(engine_dir, name) if engine_status == "ok" else []
        control_lines = read(control_dir, name) if control_status == "ok" else []
        results.append(compare.compare_site(name, engine_status, control_status, engine_lines, control_lines, limit))
    return results


def read(folder: Path, name: str) -> list[str]:
    return (folder / f"{name}.txt").read_text(encoding="utf-8").splitlines()


def build(engine_dir: Path, control_dir: Path, title: str | None = None, limit: int = 25) -> str:
    """The report text for the run folders `engine_dir` and `control_dir`."""
    engine, control = rundata.load_run(engine_dir), rundata.load_run(control_dir)
    results = results_of(engine_dir, control_dir, engine, control, limit)
    name = control_name(control)
    lines = header(engine, control, title) + summary_table(results, name) + [""]
    interesting = [result for result in results if result.differing or result.engine_only or result.control_only
                   or not result.compared]
    if interesting:
        lines += ["## Details", ""]
        for result in interesting:
            lines += detail(result, name)
    return "\n".join(lines).rstrip() + "\n"
