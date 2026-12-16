"""The release key setup: the seed formats it accepts, the backup it never overwrites, the line for the service."""

from __future__ import annotations

import base64

import pytest

import release_key
from common import REPO

SEED = bytes(range(32))
URLSAFE = base64.urlsafe_b64encode(bytes(range(250, 256)) * 5 + bytes(2)).rstrip(b"=")


@pytest.mark.parametrize("raw", [SEED, base64.b64encode(SEED) + b"\n", SEED.hex().encode() + b"\r\n",
                                 base64.urlsafe_b64encode(SEED).rstrip(b"=") + b"\n"])
def test_the_seed_is_read_from_raw_base64_or_hex(raw):
    assert release_key.parse_seed(raw) == SEED


def test_something_else_is_not_a_seed():
    with pytest.raises(SystemExit, match="32-byte seed"):
        release_key.parse_seed(b"not a key")


def test_the_backup_is_written_once_and_never_inside_the_repository(tmp_path):
    target = tmp_path / "release.seed"
    release_key.write_backup(target, SEED)
    assert base64.b64decode(target.read_bytes()) == SEED
    with pytest.raises(FileExistsError):
        release_key.write_backup(target, bytes(32))
    with pytest.raises(SystemExit, match="inside the repository"):
        release_key.write_backup(REPO / "engine" / "release.seed", SEED)
    assert not (REPO / "engine" / "release.seed").exists()


def test_the_line_for_the_service_lists_all_32_bytes():
    line = release_key.rust_line(SEED)
    assert line.count("0x") == 32 and line.startswith("pub const RELEASE_KEYS: &[PublicKey] = &[[0x00, 0x01")


def test_the_channel_line_names_the_channel_of_the_repository():
    assert release_key.channel_line("owner/lb") == (
        'pub const RELEASE_CHANNEL_URL: Option<&str> = Some('
        '"https://github.com/owner/lb/releases/download/engine-channel/channel.json");')


def test_a_url_safe_seed_with_its_special_characters_is_read():
    seed = bytes(range(250, 256)) * 5 + bytes(2)
    assert b"-" in URLSAFE or b"_" in URLSAFE
    assert release_key.parse_seed(URLSAFE + b"\n") == seed
