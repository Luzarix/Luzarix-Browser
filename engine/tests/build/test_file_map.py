"""`file_map.py`: what the map knows, by the service's rules for globs."""

import file_map


def test_names_the_files_the_map_does_not_know(tmp_path):
    for name in ("Default/Sessions_Encrypted/Tabs_1", "Default/Local Storage/leveldb/LOCK", "Default/Network/Cookies",
                 "Default/Cookies-journal", "Default/EncryptedBookmarks2", "Default/Something Else", "Other/Cookies"):
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b"")
    assert file_map.unmapped(tmp_path) == ["Default/Something Else", "Other/Cookies"]


def test_a_star_stays_within_a_name():
    assert file_map.pattern("Default/*").fullmatch("Default/a") and not file_map.pattern("Default/*").fullmatch("Default/a/b")
    assert file_map.pattern("**/LOCK").fullmatch("LOCK") and file_map.pattern("a/**").fullmatch("a/b/c")
