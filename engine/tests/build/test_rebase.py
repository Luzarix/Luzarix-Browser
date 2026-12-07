"""Pure parts of the rebase rehearsal (WU-A-09): splitting a diff by file, reading GNU patch's report, created files
and the per-folder summary."""

from __future__ import annotations

import rebase
import rebase_sparse

DIFF = """diff --git a/a/one.cc b/a/one.cc
--- a/a/one.cc
+++ b/a/one.cc
@@ -1,1 +1,2 @@
 x
+y
diff --git a/b/two.cc b/b/two.cc
--- a/b/two.cc
+++ b/b/two.cc
@@ -3,1 +3,1 @@
-z
+w
"""


def test_a_diff_splits_by_the_file_it_changes():
    sections = rebase_sparse.file_sections(DIFF)
    assert sorted(sections) == ["a/one.cc", "b/two.cc"]
    assert "+y" in sections["a/one.cc"] and "+w" not in sections["a/one.cc"]


def test_patch_output_is_read_hunk_by_hunk():
    output = ("Hunk #1 succeeded at 152 (offset -1 lines).\nHunk #2 succeeded at 62 with fuzz 2 (offset 3 lines).\n"
              "Hunk #3 FAILED at 525.\n")
    assert rebase.HUNK.findall(output) == [("succeeded", "", "-1"), ("succeeded", "2", "3"), ("FAILED", "", "")]


def test_created_files_are_found(tmp_path):
    patch = tmp_path / "new.patch"
    patch.write_text("--- /dev/null\n+++ b/third_party/x.h\n@@ -0,0 +1 @@\n+// x\n", encoding="utf-8")
    assert rebase.created_files([patch]) == {"third_party/x.h"}


def test_conflicts_are_summed_per_folder():
    results = [{"patch": "luzarix/20-fingerprint/a.patch", "applies": False, "failed": 2, "fuzz": 1, "offset": 3},
               {"patch": "luzarix/20-fingerprint/b.patch", "applies": True, "failed": 0, "fuzz": 0, "offset": 1},
               {"patch": "luzarix/30-network/c.patch", "applies": True, "failed": 0, "fuzz": 0, "offset": 0}]
    assert rebase.by_folder(results) == {
        "20-fingerprint": {"patches": 2, "conflicting": 1, "failed_hunks": 2, "fuzz_or_offset": 5},
        "30-network": {"patches": 1, "conflicting": 0, "failed_hunks": 0, "fuzz_or_offset": 0}}
