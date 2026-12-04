"""Unit tests of the document checker."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import check_docs as docs  # noqa: E402


def test_links_skip_fenced_code():
    text = "[a](a.md)\n```\n[b](b.md)\n```\n[c](https://example.com)"
    assert docs.links(text) == ["a.md", "https://example.com"]


def test_broken_and_external_links(tmp_path, monkeypatch):
    monkeypatch.setattr(docs, "REPO", tmp_path)
    (tmp_path / "there.md").write_text("x", encoding="utf-8")
    page = tmp_path / "page.md"
    page.write_text("[ok](there.md#part) [web](https://x.example) [anchor](#top) [gone](missing.md)",
                    encoding="utf-8")
    assert docs.broken_links(page) == ["page.md: broken link missing.md"]


def test_register_rows_need_an_owner(tmp_path, monkeypatch):
    monkeypatch.setattr(docs, "REPO", tmp_path)
    register = tmp_path / "conflicts.md"
    register.write_text(
        "| # | Risk | Owner |\n|---|---|---|\n| 1 | a | WU-B1-01 |\n| 3a | b | — |\n| 4 | c | WU-E-07 |\n",
        encoding="utf-8",
    )
    assert docs.rows_without_owner(register) == ["conflicts.md: row 3a has no owner work unit"]
