"""The real names of sites come back exactly, and only where the list says so."""

from __future__ import annotations

from types import SimpleNamespace

import pytest
from apply_series import apply_series, series_patches, touched_files
from common import ENGINE
from conftest import diff, write_series
from site_names import LIST, SiteNames, chosen, lines_of, site_names

# As ungoogled-chromium writes them: parts of a name in groups, conditions around it, a second name of the same form.
RULES = [r"fonts(\\*?)\.googleapis(\\*?)\.com#f0ntz\g<1>.9oo91e8p1\g<2>.qjz9zk",
         r"google([A-Za-z\-]*?\\*?)\.com(?!mon)#9oo91e\g<1>.qjz9zk",
         r"(?<!http://schemas.)android(\\*?)\.com#8n6r01d\g<1>.qjz9zk",
         r"goo\.gl(e?)#goo.gl\g<1>.qjz9zk"]


def names(*files: str) -> SiteNames:
    return SiteNames(RULES, set(files))


@pytest.mark.parametrize("real", [
    "play() failed. https://goo.gl/xX8pDD", "https://goo.gle/3pcd", "www.google.com and fcm.googleapis.com/wp/",
    r"(google-analytics\\.com/ga\\.js", "fonts.googleapis.com", "http://schemas.android.com/apk https://android.com/pay",
    "google.common.stuff", "no names at all \xff",
])
def test_the_way_back_is_exact(real):
    rules = names()
    masked = rules.through(rules.masking, real)
    assert rules.restored("a.cc", masked.encode("latin-1")) == real.encode("latin-1")


def test_a_name_that_was_never_masked_stops_the_build():
    with pytest.raises(SystemExit, match=r"a\.cc: the way back"):
        names().restored("a.cc", b"https://goo.gl.qjz9zk/1 https://goo.gl/2")


def test_an_unknown_mask_stops_the_build():
    with pytest.raises(SystemExit, match=r"a\.cc: the way back"):
        names().restored("a.cc", b"https://un6n0wn.qjz9zk/")


def test_the_list_names_masked_files_only():
    masked = ["x/a.cc", "x/b.grd", "x/c.grd"]
    assert chosen(["x/a.cc", "x/*.grd"], masked) == set(masked)
    with pytest.raises(SystemExit, match="x/gone.cc"):
        chosen(["x/gone.cc"], masked)


def test_listed_files_get_their_names_patched_or_not(fake, patch_bin):
    for name in ("a.txt", "c.txt"):
        (fake["tree"] / name).write_text("https://goo.gl.qjz9zk/1\n", encoding="utf-8")
    write_series(fake["patches"], {"one.patch": diff("a.txt", ["https://goo.gl.qjz9zk/1"],
                                                     ["https://goo.gl.qjz9zk/1", "hook"])})
    arguments = (fake["tree"], fake["patches"], fake["component"], fake["state"], patch_bin)
    changed = apply_series(*arguments, names("a.txt", "c.txt"))
    assert {"a.txt", "c.txt"} <= set(changed)
    assert (fake["tree"] / "a.txt").read_text() == "https://goo.gl/1\nhook\n"
    assert (fake["tree"] / "c.txt").read_text() == "https://goo.gl/1\n"
    assert apply_series(*arguments, names("a.txt", "c.txt")) == []
    # A file that leaves the list is masked again.
    assert apply_series(*arguments, names("a.txt")) == ["c.txt"]
    assert (fake["tree"] / "c.txt").read_text() == "https://goo.gl.qjz9zk/1\n"


def test_a_listed_file_must_be_in_the_tree(fake, patch_bin):
    with pytest.raises(SystemExit, match=r"gone\.txt is not in the tree"):
        apply_series(fake["tree"], fake["patches"], fake["component"], fake["state"], patch_bin, names("gone.txt"))


def test_our_patches_bring_no_real_name_into_a_listed_file():
    listed = lines_of(LIST)
    assert len(listed) == len(set(listed))
    for patch in series_patches(ENGINE / "patches"):
        for rel in touched_files([patch]) & set(listed):
            text = patch.read_text(encoding="utf-8").split(f"+++ b/{rel}\n", 1)[1].split("\n--- ", 1)[0]
            added = "\n".join(line for line in text.splitlines() if line.startswith("+"))
            assert not any(site in added for site in ("google.com", "goo.gl/", "chromium.org", "youtube.com")), rel


def test_the_rules_come_from_ungoogled_chromium(tmp_path):
    (tmp_path / "domain_regex.list").write_text("\n".join(RULES) + "\n", encoding="utf-8")
    (tmp_path / "domain_substitution.list").write_text("x/a.cc\nx/b.cc\n", encoding="utf-8")
    listed = tmp_path / "list"
    listed.write_text("# why\nx/a.cc  # because\n\n", encoding="utf-8")
    assert site_names(SimpleNamespace(ungoogled=tmp_path), listed).files == {"x/a.cc"}
