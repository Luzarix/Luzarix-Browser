"""Expected surface values of a device model and the PNG decoder of the surface check (WU-A-06)."""

from __future__ import annotations

import json
import struct
import zlib

import pytest

import surfaces_check
import surfaces_expect


def png(width: int, height: int, rows: list[bytes], filters: list[int]) -> bytes:
    def chunk(kind: bytes, body: bytes) -> bytes:
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    raw = b"".join(bytes([f]) + row for f, row in zip(filters, rows))
    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")


def test_brands_are_greased_and_ordered_like_chrome_158():
    assert surfaces_expect.brands("158.0.8127.107", full=False) == [
        {"brand": "Chromium", "version": "158"},
        {"brand": "Not.A/Brand", "version": "24"},
        {"brand": "Google Chrome", "version": "158"},
    ]
    full = surfaces_expect.brands("158.0.8127.107", full=True)
    assert full[1] == {"brand": "Not.A/Brand", "version": "24.0.0.0"}
    assert surfaces_expect.sec_ch_ua(full[:1]) == '"Chromium";v="158.0.8127.107"'


@pytest.mark.parametrize("build, version", [("19045", "10.0.0"), ("22631", "15.0.0"), ("26100", "19.0.0"),
                                            ("26200", "19.0.0"), ("9600", "0.0.0")])
def test_windows_platform_version_follows_the_build(build, version):
    assert surfaces_expect.platform_version({"name": "windows", "build": build}) == version


def test_the_model_of_the_check_expects_its_own_values():
    model = json.loads((surfaces_check.SURFACES / "models" / "windows10-gtx1650.json").read_text(encoding="utf-8"))
    exp = surfaces_expect.expected(model, "158.0.8127.107")
    assert exp["user_agent"].endswith("Chrome/158.0.0.0 Safari/537.36")
    assert exp["platform_version"] == "10.0.0"
    assert exp["hardware_concurrency"] == 4
    assert "GTX 1650" in exp["webgl_renderer"]


def test_png_decoder_undoes_every_filter():
    rows = [bytes(range(i * 8, i * 8 + 8)) for i in range(5)]
    data = png(2, 5, rows, [0, 1, 2, 3, 4])
    assert surfaces_expect.decode_png(data) == (2, 5, b"".join(
        bytes(_unfiltered(rows, i)) for i in range(5)))


def _unfiltered(rows: list[bytes], index: int) -> bytes:
    """What a decoder must output for row `index` of `png()`'s input (each row was stored with filter `index`)."""
    out: list[bytearray] = []
    for i, row in enumerate(rows):
        line = bytearray(row)
        previous = out[-1] if out else bytearray(len(row))
        for x in range(len(line)):
            left = line[x - 4] if x >= 4 else 0
            up, corner = previous[x], previous[x - 4] if x >= 4 else 0
            if i == 1:
                line[x] = (line[x] + left) & 0xFF
            elif i == 2:
                line[x] = (line[x] + up) & 0xFF
            elif i == 3:
                line[x] = (line[x] + (left + up) // 2) & 0xFF
            elif i == 4:
                p = left + up - corner
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - corner)
                line[x] = (line[x] + (left if pa <= pb and pa <= pc else up if pb <= pc else corner)) & 0xFF
        out.append(line)
    return bytes(out[index])


def test_accept_language_is_written_with_chrome_q_values():
    assert surfaces_expect.accept_language(["de-DE", "de", "en-US", "en"]) == "de-DE,de;q=0.9,en-US;q=0.8,en;q=0.7"
    assert surfaces_expect.accept_language(["l"] * 12).endswith("l;q=0.1,l;q=0.1,l;q=0.1")


def test_battery_of_a_desktop_and_of_a_laptop():
    assert surfaces_expect.battery({"battery": "none"})["charging_time"] == 0
    laptop = surfaces_expect.battery({"battery": {"level_percent": 64, "charging": False}})
    assert laptop == {"charging": False, "level": 0.64, "charging_time": "Infinity", "discharging_time": "Infinity"}
