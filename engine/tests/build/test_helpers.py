"""Small pure parts of the build scripts: hashes files, `set` output, args composition, pinned versions."""

from __future__ import annotations

from pathlib import Path

import common
import configure
import fetch
from common import Layout, Pins
from vs_env import parse_set_output

HASHES = """md5  3d401c37d775a082a7c046c109458202  chromium-158.0.8127.107-lite.tar.xz
sha256  660ab903396da3b8fbcbf3a19cc14843ba50925aeb4a2ec9d7d0885cfa94d6a6  chromium-158.0.8127.107-lite.tar.xz
"""


def test_sha256_is_read_from_the_hashes_file():
    assert fetch.expected_sha256(HASHES, "chromium-158.0.8127.107-lite.tar.xz").startswith("660ab903")


def test_set_output_is_parsed():
    env = parse_set_output("PATH=C:\\a;C:\\b\nINCLUDE=x=y\n=C:=C:\\\nnot a line\n")
    assert env == {"PATH": "C:\\a;C:\\b", "INCLUDE": "x=y"}


def test_pins_are_read_from_the_repository():
    pins = Pins.read()
    assert pins.chromium.count(".") == 3
    assert len(pins.ungoogled) == 40 and len(pins.ungoogled_windows) == 40


def test_dev_args_come_last(tmp_path, monkeypatch):
    layout = Layout(tmp_path, "158.0.8127.107")
    for path, text in [(layout.ungoogled / "flags.gn", "is_official_build=true\n"),
                       (layout.ungoogled_windows / "flags.windows.gn", "is_component_build=true\n")]:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    monkeypatch.setattr(configure, "libclang_lines", lambda _: 'v8_metagen_libclang_so="x"\n')
    text = configure.compose_args(layout, "dev")
    assert text.index("is_official_build=true") < text.index("is_official_build = false")
    assert text.index("is_component_build=true") < text.index("is_component_build = false")
    assert text.rstrip().endswith('v8_metagen_libclang_so="x"')


def test_download_copies_a_file_url(tmp_path):
    source = tmp_path / "source.bin"
    source.write_bytes(b"x" * 1000)
    target = tmp_path / "copy.bin"
    fetch.download(Path(source).as_uri(), target)
    assert target.read_bytes() == source.read_bytes()
    assert not target.with_name("copy.bin.part").exists()


def test_missing_prerequisites_names_each_component(tmp_path):
    from vs_env import SDK_VERSION, missing_prerequisites

    install, kits = tmp_path / "vs", tmp_path / "kits"
    assert len(missing_prerequisites(install, kits)) == 3
    build = install / "VC" / "Auxiliary" / "Build"
    build.mkdir(parents=True)
    (build / "Microsoft.VCToolsVersion.default.txt").write_text("14.51.36231\n", encoding="utf-8")
    atl = install / "VC" / "Tools" / "MSVC" / "14.51.36231" / "atlmfc" / "include"
    atl.mkdir(parents=True)
    (atl / "atlbase.h").write_text("", encoding="utf-8")
    (kits / "Include" / SDK_VERSION / "um").mkdir(parents=True)
    (kits / "Include" / SDK_VERSION / "um" / "windows.h").write_text("", encoding="utf-8")
    missing = missing_prerequisites(install, kits)
    assert len(missing) == 1 and "Debugging Tools" in missing[0]


def test_tools_are_placed_where_build_actions_look(tmp_path):
    layout = Layout(tmp_path, "158.0.8127.107")
    llvm = layout.src / "third_party" / "llvm-build" / "Release+Asserts" / "bin"
    llvm.mkdir(parents=True)
    (llvm / "clang-format.exe").write_bytes(b"format")
    gn = tmp_path / "gn.exe"
    gn.write_bytes(b"gn")
    (layout.src / "buildtools").mkdir(parents=True)
    (layout.src / "buildtools" / "win").write_bytes(b"stray format")
    configure.place_tools(layout, gn)
    folder = layout.src / "buildtools" / "win"
    assert (folder / "gn.exe").read_bytes() == b"gn"
    assert (folder / "clang-format.exe").read_bytes() == b"stray format"
    configure.place_tools(layout, gn)
    assert sorted(p.name for p in folder.iterdir()) == ["clang-format.exe", "gn.exe"]


def test_the_patch_of_the_tree_comes_first_then_the_one_of_git(tmp_path):
    in_tree = tmp_path / "patch.exe"
    in_tree.write_bytes(b"")
    assert common.find_patch(in_tree) == str(in_tree)
    assert common.find_patch(tmp_path / "absent.exe") == common.find_patch()
