"""The refresh after a move (WU-A-09): patches written again as exact diffs against the new base."""

from __future__ import annotations

import rebase_refresh

LINES = "".join(f"line {n}\n" for n in range(1, 21))


def test_a_changed_file_gets_the_series_header_and_three_lines_of_context():
    after = LINES.replace("line 10\n", "line 10\nadded\n")
    text = rebase_refresh.file_diff("x/y.cc", LINES.encode(), after.encode())
    assert text.startswith("diff --git a/x/y.cc b/x/y.cc\n--- a/x/y.cc\n+++ b/x/y.cc\n@@ -8,6 +8,7 @@\n")
    assert "+added\n" in text and " line 7\n" not in text


def test_a_created_file_is_written_from_dev_null():
    text = rebase_refresh.file_diff("n.h", None, b"one\ntwo\n")
    assert text == "diff --git a/n.h b/n.h\nnew file mode 100644\n--- /dev/null\n+++ b/n.h\n@@ -0,0 +1,2 @@\n+one\n+two\n"


def test_a_missing_final_newline_is_marked():
    text = rebase_refresh.file_diff("e.txt", b"a\n", b"a\nb")
    assert text.endswith("+b\n\\ No newline at end of file\n")


def test_the_series_is_refreshed_against_the_moved_base(tmp_path, patch_bin):
    base = tmp_path / "base"
    base.mkdir()
    (base / "f.cc").write_bytes(("top\n" + LINES).encode())
    patches = tmp_path / "patches"
    (patches / "g").mkdir(parents=True)
    old = rebase_refresh.file_diff("f.cc", LINES.encode(), LINES.replace("line 5\n", "line 5\nhook\n").encode())
    (patches / "g" / "hook.patch").write_bytes(old.encode())
    texts = rebase_refresh.refreshed(base, [patches / "g" / "hook.patch"], patches, tmp_path / "resolved",
                                     tmp_path / "work", patch_bin)
    assert rebase_refresh.write_series(texts) == ["hook.patch"]
    refreshed = (patches / "g" / "hook.patch").read_text(encoding="utf-8")
    assert "@@ -3,6 +3,7 @@" in old and "@@ -4,6 +4,7 @@" in refreshed and "+hook\n" in refreshed
    assert rebase_refresh.write_series(texts) == []
