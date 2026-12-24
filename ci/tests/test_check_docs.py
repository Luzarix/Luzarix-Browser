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


def test_risks_need_a_test_that_exists(tmp_path, monkeypatch):
    monkeypatch.setattr(docs, "REPO", tmp_path)
    (tmp_path / "tests").mkdir()
    (tmp_path / "tests" / "there.py").write_text("", encoding="utf-8")
    register = tmp_path / "conflicts.md"
    rows = ["`tests/there.py` case `one`, `beside.py`", "`tests/gone.py`", "later: on a Mac (WU-E-07)", "some day"]
    register.write_text("\n".join(f"| {n} | risk | {test} |" for n, test in enumerate(rows, 1)), encoding="utf-8")
    assert docs.risks_without_test(register) == ["conflicts.md: row 2 names a missing test: tests/gone.py",
                                                 "conflicts.md: row 4 names no test"]


def test_an_example_block_must_be_its_file(tmp_path):
    (tmp_path / "a.py").write_text("print(1)\n", encoding="utf-8")
    guide = tmp_path / "guide.md"
    guide.write_text("<!-- example: a.py -->\n```python\nprint(2)\n```\n", encoding="utf-8")
    assert len(docs.embed_examples(guide)) == 1
    assert docs.embed_examples(guide, write=True) == []
    assert docs.embed_examples(guide) == []
    assert "print(1)\n```" in guide.read_text(encoding="utf-8")


def test_an_example_without_its_file_is_reported(tmp_path):
    guide = tmp_path / "guide.md"
    guide.write_text("<!-- example: gone.py -->\n```python\n```\n", encoding="utf-8")
    assert docs.embed_examples(guide, write=True)
