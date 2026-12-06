"""Unit tests of the patch footprint measure."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import patch_footprint as footprint  # noqa: E402

DIFF = """diff --git a/third_party/blink/renderer/core/frame/navigator.cc b/third_party/blink/renderer/core/frame/navigator.cc
--- a/third_party/blink/renderer/core/frame/navigator.cc
+++ b/third_party/blink/renderer/core/frame/navigator.cc
@@ -10,3 +10,4 @@
 #include "a.h"
-#include "b.h"
+#include "c.h"
+#include "luzarix/renderer/fingerprint/navigator/values.h"
diff --git a/luzarix/renderer/fingerprint/navigator/values.cc b/luzarix/renderer/fingerprint/navigator/values.cc
--- /dev/null
+++ b/luzarix/renderer/fingerprint/navigator/values.cc
@@ -0,0 +1,2 @@
+int a;
+int b;
"""


def test_own_component_files_are_not_counted():
    assert footprint.touched_lines(DIFF) == {"third_party/blink/renderer/core/frame/navigator.cc": 3}


def test_empty_series_has_no_footprint(tmp_path):
    (tmp_path / "series").write_text("# comment only\n\n", encoding="utf-8")
    assert footprint.measure(tmp_path) == {"patches": 0, "files": 0, "lines": 0, "per_file": {}}


def test_series_sums_patches(tmp_path):
    (tmp_path / "luzarix").mkdir()
    (tmp_path / "luzarix" / "one.patch").write_text(DIFF, encoding="utf-8")
    (tmp_path / "luzarix" / "two.patch").write_text(DIFF, encoding="utf-8")
    (tmp_path / "series").write_text("luzarix/one.patch\nluzarix/two.patch\n", encoding="utf-8")
    result = footprint.measure(tmp_path)
    assert (result["patches"], result["files"], result["lines"]) == (2, 1, 6)


def test_repository_series_names_patches_whose_folders_list_their_hooks():
    names = footprint.read_series(footprint.PATCHES / "series")
    assert names, "the series has patches since spike A-01"
    for name in names:
        patch = footprint.PATCHES / name
        assert patch.exists(), name
        readme = patch.parent / "README.md"
        assert readme.exists() and patch.name in readme.read_text(encoding="utf-8"), f"{readme} names {patch.name}"
    assert footprint.measure(footprint.PATCHES)["files"] > 0
