"""Unit tests of the code rules checker (pure functions only; the workspace itself is checked by ci/check.ps1)."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import check_code_rules as rules  # noqa: E402

BANNED = {"fix", "universal", "fast", "super", "new", "v2", "temp", "hack"}


def test_words_split_snake_camel_and_kebab():
    assert rules.words("parse_FastPath-temp") == ["parse", "fast", "path", "temp"]


def test_banned_word_found_in_camel_case():
    assert rules.banned_in("SuperParser", BANNED) == {"super"}


def test_neutral_name_passes():
    assert rules.banned_in("profile_store", BANNED) == set()


def test_word_inside_another_word_is_not_banned():
    assert rules.banned_in("prefix_fixture", BANNED) == set()


def test_rust_comments_and_strings_are_ignored():
    code = 'let a = "fn quick_hack()"; // fn fix_it()\nfn parse() {}'
    stripped = rules.strip_comments_and_strings(code, ".rs")
    assert "hack" not in stripped and "fix_it" not in stripped and "fn parse" in stripped


def test_python_docstrings_are_ignored():
    code = '"""def temp_value(): pass"""\ndef read_value():\n    return 1\n'
    stripped = rules.strip_comments_and_strings(code, ".py")
    assert "temp_value" not in stripped and "def read_value" in stripped


def test_rust_item_pattern_finds_functions_and_types():
    found = rules.ITEM_PATTERNS[".rs"].findall("pub struct ProfileStore; fn open_store() {} const fn size() {}")
    assert found == ["ProfileStore", "open_store", "size"]


def test_the_rust_client_and_its_examples_have_their_groups():
    assert rules.group_of(rules.CLIENTS / "rust" / "Cargo.toml") == "clients"
    assert rules.group_of(rules.CLIENTS / "examples" / "rust-view" / "Cargo.toml") == "bins"
