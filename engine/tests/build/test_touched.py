"""The compile gate: sources the series touches, and their objects from ninja's compilation database."""

from __future__ import annotations

import touched

DATABASE = r'''[
  {
    "directory": "C:\\lb\\src\\out\\official",
    "command": "clang-cl.exe /c ../../chrome/browser/profiles/profile_impl.cc /Foobj/chrome/browser/profiles/misc/profile_impl.obj",
    "file": "../../chrome/browser/profiles/profile_impl.cc",
    "output": "obj/chrome/browser/profiles/misc/profile_impl.obj"
  },
  {
    "directory": "C:\\lb\\src\\out\\official",
    "command": "clang-cl.exe /c ../../base/files/file.cc",
    "file": "../../base/files/file.cc",
    "output": "obj/base/base/file.obj"
  },
  {
    "directory": "C:\\lb\\src\\out\\official",
    "command": "clang-cl.exe /c ../../luzarix/browser/control/control_server.cc",
    "file": "../../luzarix/browser/control/control_server.cc",
    "output": "obj/luzarix/browser/control/control/control_server.obj"
  }
]'''


def test_objects_are_found_for_the_wanted_sources_only():
    wanted = {"chrome/browser/profiles/profile_impl.cc", "luzarix/browser/control/control_server.cc",
              "luzarix/browser/win_only.cc"}
    found = touched.objects_of(DATABASE.splitlines(), wanted)
    assert found == {
        "chrome/browser/profiles/profile_impl.cc": "obj/chrome/browser/profiles/misc/profile_impl.obj",
        "luzarix/browser/control/control_server.cc": "obj/luzarix/browser/control/control/control_server.obj"}


def test_wanted_sources_are_the_series_files_and_the_component_as_compiled(tmp_path):
    patches = tmp_path / "patches"
    (patches / "g").mkdir(parents=True)
    (patches / "series").write_text("g/a.patch\n", encoding="utf-8")
    (patches / "g" / "a.patch").write_text(
        "diff --git a/x/one.cc b/x/one.cc\n--- a/x/one.cc\n+++ b/x/one.cc\n@@ -1 +1 @@\n-a\n+b\n"
        "diff --git a/x/one.h b/x/one.h\n--- a/x/one.h\n+++ b/x/one.h\n@@ -1 +1 @@\n-a\n+b\n"
        "diff --git a/x/BUILD.gn b/x/BUILD.gn\n--- a/x/BUILD.gn\n+++ b/x/BUILD.gn\n@@ -1 +1 @@\n-a\n+b\n",
        encoding="utf-8")
    component = tmp_path / "component"
    (component / "browser").mkdir(parents=True)
    (component / "browser" / "start.cc").write_text("//\n", encoding="utf-8")
    (component / "browser" / "start.h").write_text("//\n", encoding="utf-8")
    assert touched.wanted_sources(patches, component) == {"x/one.cc", "luzarix/browser/start.cc"}
