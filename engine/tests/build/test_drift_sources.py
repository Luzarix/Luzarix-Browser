"""What a new Chromium changes, found in its source: Chromium's own lists, the functions our patches work in, the layers
below them."""

from __future__ import annotations

import json

import drift_code
import drift_exposed
import drift_layers
import pytest
from chrome_launches import listed

STABLE = drift_exposed.LISTINGS[0]
WINDOW = f"{STABLE}/webexposed/global-interface-listing-expected.txt"
WORKER = f"{STABLE}/webexposed/global-interface-listing-dedicated-worker-expected.txt"
CSS = f"{STABLE}/webexposed/css-properties-as-js-properties-expected.txt"


class FakeTree:
    """A Chromium version of a few files."""

    def __init__(self, version: str, files: dict[str, str]):
        self.version, self.files = version, files

    def text(self, path):
        return self.files.get(path)

    def texts(self, paths):
        return {path: self.files.get(path) for path in paths}

    def listing(self, folder):
        return {path: text for path, text in self.files.items() if path.startswith(folder + "/")}

    def folder(self, folder, suffix):
        return {path: text for path, text in self.listing(folder).items() if path.endswith(suffix)}


def trees(old: dict[str, str], new: dict[str, str]) -> tuple[FakeTree, FakeTree]:
    return FakeTree("1.0.0.0", old), FakeTree("2.0.0.0", new)


def switch(name: str, status: str) -> str:
    return f'data: [ {{ name: "{name}", status: {status}, }}, ]'


def test_an_interface_that_changed_in_windows_and_workers_is_one_finding():
    head = "This test documents\n[INTERFACES]\ninterface Port\n    getter name\n"
    old = {WINDOW: head, WORKER: "[Worker] interface Port\n[Worker]     getter name\n", CSS: "color\n"}
    new = {WINDOW: head + "    getter speed\n[GLOBAL OBJECT]\n    attribute fence\n",
           WORKER: "[Worker] interface Port\n[Worker]     getter name\n[Worker]     getter speed\n",
           CSS: "color\ncorner\n"}
    found = {finding.name: finding.lines for finding in drift_exposed.exposed(*trees(old, new))}
    assert found == {"Port": ("dedicated-worker:", "+   getter speed", "window:", "+   getter speed"),
                     "global object": ("window:", "+ [GLOBAL OBJECT]", "+   attribute fence"),
                     "css-properties-as-js-properties": ("+ corner",)}


def test_listings_that_moved_elsewhere_are_an_error_and_not_no_change():
    with pytest.raises(ValueError, match="listings elsewhere"):
        drift_exposed.exposed(*trees({WINDOW: "interface A\n"}, {"other/file": ""}))


def test_a_field_counts_from_the_version_its_switch_is_stable_in():
    idl = f"{drift_exposed.DEFINITIONS[1]}/webgpu/gpu.idl"
    text = ("dictionary Info { DOMString vendor; [RuntimeEnabled=Cores] long cores; }; // long gone;\n"
            "enum Kind { \"a\" };")
    old, new = ({idl: text, drift_exposed.FEATURES: switch("Cores", status)}
                for status in ('{"Win": "test", "default": "stable"}', '"stable"'))
    found = drift_exposed.dictionaries(*trees(old, new))
    assert [(finding.name, finding.lines) for finding in found] == [("dictionary Info", ("+ long cores",))]
    assert drift_exposed.features(*trees(old, new))[0].lines == ("+ Cores: test -> stable",)


FUNCTION = """#include "a.h"
namespace blink {{
int First() {{
  return 1;
}}

String Renderer(int name) {{
  // {comment}
  return {value};
}}

int Last() {{
  return {last};
}}
}}  // namespace blink
"""
PATCH = """--- a/x/webgl.cc
+++ b/x/webgl.cc
@@ -40,3 +40,6 @@ String Renderer(int name) {
   // comment
+  if (auto own = luzarix::Renderer(name)) {
+    return *own;
+  }
   return Driver();
 }
"""


def patched(tmp_path, monkeypatch, old: str, new: str) -> list:
    folder = tmp_path / "patches"
    (folder / "luzarix").mkdir(parents=True)
    (folder / "luzarix/webgl.patch").write_text(PATCH, encoding="utf-8")
    (folder / "series").write_text("luzarix/webgl.patch\n", encoding="utf-8")
    monkeypatch.setattr(drift_code, "PATCHES", folder)
    settings = {"folders": ["luzarix/"], "why": "w"}
    return drift_code.patched(*trees({"x/webgl.cc": old}, {"x/webgl.cc": new}), settings, set())


def test_a_change_in_the_function_a_patch_works_in_is_a_finding(tmp_path, monkeypatch):
    old = FUNCTION.format(comment="comment", value="Driver()", last=1)
    found = patched(tmp_path, monkeypatch, old, FUNCTION.format(comment="words", value="Short(Driver())", last=2))
    assert [(finding.name, finding.lines) for finding in found] == [
        ("webgl", ("x/webgl.cc:", "- return Driver();", "+ return Short(Driver());"))]


def test_a_change_beside_it_or_in_words_only_is_none(tmp_path, monkeypatch):
    old = FUNCTION.format(comment="comment", value="Driver()", last=1)
    assert patched(tmp_path, monkeypatch, old, FUNCTION.format(comment="words", value="Driver()", last=2)) == []


def test_a_watched_file_counts_as_a_whole_and_when_it_is_gone():
    surfaces = {"screen": {"why": "w", "files": ["a.cc", "b.cc"]}, "fonts": {"why": "w", "files": ["c.cc"]}}
    old = {"a.cc": "int a;\n", "b.cc": "int b;\n", "c.cc": "int c;\n"}
    found = drift_code.watched(*trees(old, {"a.cc": "int  a;\nint d;\n", "c.cc": "int c; \n"}), surfaces)
    assert [(finding.name, finding.lines) for finding in found] == [
        ("screen", ("a.cc:", "+ int d;", "b.cc: gone with Chromium 2.0.0.0"))]


def test_a_layer_counts_where_a_page_may_tell(monkeypatch, tmp_path):
    def patch(path: str, line: str) -> str:
        return f"--- a/{path}\n+++ b/{path}\n@@ -1 +1,2 @@\n x\n+{line}\n"

    sides = {"old": {"a.patch": patch("content/a.cc", "one"), "ui.patch": patch("chrome/browser/ui/a.cc", "one")},
             "new": {"a.patch": patch("content/a.cc", "two"), "ui.patch": patch("chrome/browser/ui/a.cc", "two"),
                     "b.patch": patch("chrome/browser/ui/b.cc", "one")}}
    monkeypatch.setattr(drift_layers, "patches_of", lambda url, commit, cache: sides[commit])
    old, new = ({"ungoogled": side, "ungoogled_windows": "same"} for side in ("old", "new"))
    found = {finding.name: finding.lines for finding in drift_layers.ungoogled(old, new, tmp_path)}
    assert found == {"a.patch": ("- content/a.cc: + one", "+ content/a.cc: + two"), "b.patch": ("the patch is new",)}


def test_launches_are_read_from_the_header_they_are_written_in():
    header = ('kLaunchedOn = {\n    // Study / Arm\n    "Dns:a/1%2C2/b/"\n    "3",\n    "Plain",\n};\n'
              'kLaunchedOff = {\n    "Fenced",\n};\n')
    assert listed(header) == ["off Fenced", "on Dns:a/1%2C2/b/3", "on Plain"]
    before, after = {"launches": ["on Plain"]}, {"launches": listed(header)}
    assert drift_layers.launched(before, after)[0].lines == ("+ off Fenced", "+ on Dns:a/1%2C2/b/3")
    assert drift_layers.launched(after, after) == []


def test_every_watched_place_is_named_once_and_says_why():
    settings = json.loads((drift_code.FINGERPRINT / "watched.json").read_text(encoding="utf-8"))
    files = [path for surface in settings["surfaces"].values() for path in surface["files"]]
    assert len(files) == len(set(files)) and all(surface["why"] for surface in settings["surfaces"].values())
