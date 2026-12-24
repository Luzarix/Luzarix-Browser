"""report.html of a surface report: one self-contained page (no scripts, nothing loaded from elsewhere)."""

from __future__ import annotations

import html
import json

# A probe's answer longer than this is cut in the page; report.json has all of it.
LIMIT = 6000
STYLE = """
:root { color-scheme: light dark; --line: #8884; --bad: #c62828; --good: #2e7d32; }
body { font: 14px/1.5 system-ui, sans-serif; max-width: 960px; margin: 24px auto; padding: 0 16px; }
table { border-collapse: collapse; width: 100%; }
td, th { border-bottom: 1px solid var(--line); text-align: left; padding: 4px 8px; vertical-align: top; }
section { border-top: 1px solid var(--line); margin-top: 24px; }
pre { white-space: pre-wrap; word-break: break-word; background: #8881; padding: 8px; margin: 4px 0; }
.fail { color: var(--bad); font-weight: 600; }
.pass { color: var(--good); }
@media (prefers-color-scheme: dark) { :root { --bad: #ff6b6b; --good: #66bb6a; } }
"""


def text(value) -> str:
    return html.escape(str(value))


def block(value) -> str:
    body = json.dumps(value, indent=1, ensure_ascii=False, sort_keys=True)
    if len(body) > LIMIT:
        body = body[:LIMIT] + "\n... (cut; report.json has all of it)"
    return f"<pre>{html.escape(body)}</pre>"


def anchor(row: dict) -> str:
    return f'row-{html.escape(row["name"])}'


def verdict(row: dict) -> str:
    kind = row["verdict"] if row["verdict"] in ("pass", "fail") else "other"
    return f'<span class="{kind}">{text(row["verdict"])}</span>'


def counted(row: dict) -> str:
    total = row["passed"] + len(row["failed"])
    return f'{row["passed"]} / {total}' if total else ""


def summary_table(rows: list[dict]) -> str:
    lines = [f'<tr><td>{text(r["number"] or "")}</td><td><a href="#{anchor(r)}">{text(r["name"])}</a></td>'
             f'<td>{verdict(r)}</td><td>{counted(r)}</td></tr>' for r in rows]
    return "<table><tr><th>#</th><th>Surface</th><th>Verdict</th><th>Checks passed</th></tr>" + "".join(lines) + \
        "</table>"


def failures(rows: list[dict]) -> str:
    """The failed rows, named before the table."""
    links = [f'<a href="#{anchor(r)}">{text(r["name"])}</a>' for r in rows if r["verdict"] == "fail"]
    return f'<p class="fail">Failed: {", ".join(links)}</p>' if links else ""


def section(row: dict) -> str:
    parts = [f'<section id="{anchor(row)}"><h2>{text(row["number"] or "")} {text(row["name"])}: {verdict(row)}</h2>',
             f'<p>{text(row["reports"].replace(chr(96), ""))}</p>']
    if row["reason"]:
        parts.append(f'<p>{text(row["reason"])}</p>')
    for failure in row["failed"]:
        parts.append(f'<p class="fail">Differs: {text(failure["check"])}</p>')
        if "detail" in failure:
            parts.append(block(failure["detail"]))
    parts.append(f'<h3>The model claims</h3>{block(row["claim"])}')
    for context, value in row["contexts"].items():
        parts.append(f'<details{" open" if row["failed"] else ""}><summary>Seen in {text(context)}</summary>'
                     f'{block(value)}</details>')
    parts.append("</section>")
    return "".join(parts)


def render(report: dict) -> str:
    about, summary = report["about"], report["summary"]
    head = "".join(f"<tr><th>{text(key)}</th><td>{text(value)}</td></tr>" for key, value in about.items())
    counts = ", ".join(f"{count} {name}" for name, count in sorted(summary["rows"].items()))
    return ("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>Surface report</title>"
            f"<style>{STYLE}</style></head><body><h1>Surface report</h1><table>{head}</table>"
            f"<p>Rows: {text(counts)}. Checks: {summary['checks_passed']} passed, "
            f"{summary['checks_failed']} failed.</p>{failures(report['rows'])}{summary_table(report['rows'])}"
            f"{''.join(section(row) for row in report['rows'])}</body></html>\n")
