"""What a device model (the lbc/1 "model" object) makes the engine report, mirroring engine/src/luzarix/core/strings,
and a PNG decoder to compare encoded canvases with getImageData. Used by `surfaces_check.py`.
"""

from __future__ import annotations

import datetime
import struct
import zlib

# Windows builds and the API contract version Chrome reports for them (core/strings/client_hints.cc).
WINDOWS_VERSIONS = [(10240, "1.0.0"), (10586, "2.0.0"), (14393, "3.0.0"), (15063, "4.0.0"), (16299, "5.0.0"),
                    (17134, "6.0.0"), (17763, "7.0.0"), (18362, "8.0.0"), (19041, "10.0.0"), (22000, "14.0.0"),
                    (22621, "15.0.0"), (26100, "19.0.0")]
GREASE_CHARS = [" ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"]
GREASE_VERSIONS = ["8", "99", "24"]
ORDERS = [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)]


def brands(engine_version: str, full: bool) -> list[dict]:
    """navigator.userAgentData brands (or the full version list) of Google Chrome at `engine_version`."""
    major = int(engine_version.split(".")[0])
    grease = {"brand": f"Not{GREASE_CHARS[major % 11]}A{GREASE_CHARS[(major + 1) % 11]}Brand",
              "version": GREASE_VERSIONS[major % 3] + (".0.0.0" if full else "")}
    version = engine_version if full else str(major)
    listed = [grease, {"brand": "Chromium", "version": version}, {"brand": "Google Chrome", "version": version}]
    out: list = [None, None, None]
    for index, position in enumerate(ORDERS[major % 6]):
        out[position] = listed[index]
    return out


def sec_ch_ua(entries: list[dict]) -> str:
    return ", ".join(f'"{e["brand"]}";v="{e["version"]}"' for e in entries)


def platform_version(os_model: dict) -> str:
    if os_model["name"] == "macos":
        return os_model["build"]
    build = int(os_model["build"].split(".")[0])
    found = "0.0.0"
    for first, version in WINDOWS_VERSIONS:
        if build >= first:
            found = version
    return found


def zone_offsets(zone: str) -> tuple[int, int] | None:
    """getTimezoneOffset() at noon on 2026-01-15 and 2026-07-15 in `zone` (None without tz data here)."""
    try:
        from zoneinfo import ZoneInfo
        info = ZoneInfo(zone)
    except Exception:  # no tz database on this Python
        return None
    offsets = []
    for month in (1, 7):
        local = datetime.datetime(2026, month, 15, 12, tzinfo=info)
        offsets.append(int(-local.utcoffset().total_seconds() // 60))
    return offsets[0], offsets[1]


def accept_language(languages: list[str]) -> str:
    """Chrome's Accept-Language for its language list: q-values falling by 0.1 from 0.9, never below 0.1."""
    parts = []
    for index, language in enumerate(languages):
        quality = max(10 - index, 1)
        parts.append(language if index == 0 else f"{language};q=0.{quality}")
    return ",".join(parts)


def battery(device: dict) -> dict:
    """getBattery() of a model: a desktop's fixed values, or a laptop's level with both estimates unknown."""
    state = device.get("battery")
    if not isinstance(state, dict):
        return {"charging": True, "level": 1, "charging_time": 0, "discharging_time": "Infinity"}
    return {"charging": state["charging"], "level": state["level_percent"] / 100, "charging_time": "Infinity",
            "discharging_time": "Infinity"}


def expected(model: dict, engine_version: str) -> dict:
    """Every value the A-06 surfaces must report for `model` (a Windows model)."""
    major = engine_version.split(".")[0]
    app_version = (f"5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{major}.0.0.0 "
                   "Safari/537.36")
    os_model = model["device"]["os"]
    return {
        "user_agent": "Mozilla/" + app_version,
        "app_version": app_version,
        "platform": "Win32",
        "brands": brands(engine_version, full=False),
        "full_version_list": brands(engine_version, full=True),
        "full_version": engine_version,
        "ch_platform": "Windows",
        "platform_version": platform_version(os_model),
        "architecture": "arm" if os_model["arch"] == "arm64" else "x86",
        "bitness": str(os_model.get("bitness", 64)),
        "hardware_concurrency": model["device"]["cpu"]["cores"],
        "timezone": model["timezone"],
        "languages": model["languages"],
        "battery": battery(model["device"]),
        "accept_language": accept_language(model["languages"]),
        "timezone_offsets": zone_offsets(model["timezone"]),
        "webgl_vendor": model["gpu"].get("unmasked_vendor"),
        "webgl_renderer": model["gpu"].get("unmasked_renderer"),
    }


def _unfilter(raw: bytes, width: int, height: int, channels: int) -> bytes:
    stride = width * channels
    out = bytearray()
    previous = bytearray(stride)
    position = 0
    for _ in range(height):
        kind = raw[position]
        line = bytearray(raw[position + 1:position + 1 + stride])
        position += 1 + stride
        for i in range(stride):
            left = line[i - channels] if i >= channels else 0
            up = previous[i]
            corner = previous[i - channels] if i >= channels else 0
            if kind == 1:
                line[i] = (line[i] + left) & 0xFF
            elif kind == 2:
                line[i] = (line[i] + up) & 0xFF
            elif kind == 3:
                line[i] = (line[i] + (left + up) // 2) & 0xFF
            elif kind == 4:
                guess = left + up - corner
                near = min((abs(guess - left), 0, left), (abs(guess - up), 1, up), (abs(guess - corner), 2, corner))
                line[i] = (line[i] + near[2]) & 0xFF
        out += line
        previous = line
    return bytes(out)


def decode_png(data: bytes) -> tuple[int, int, bytes]:
    """Width, height and RGBA bytes of an 8-bit, non-interlaced RGB or RGBA PNG."""
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    position, chunks, header = 8, b"", None
    while position < len(data):
        length, kind = struct.unpack(">I4s", data[position:position + 8])
        body = data[position + 8:position + 8 + length]
        position += 12 + length
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            chunks += body
    width, height, depth, colour, _, _, interlace = header
    if depth != 8 or colour not in (2, 6) or interlace:
        raise ValueError(f"unsupported PNG: depth {depth}, colour type {colour}, interlace {interlace}")
    channels = 4 if colour == 6 else 3
    pixels = _unfilter(zlib.decompress(chunks), width, height, channels)
    if channels == 3:
        pixels = b"".join(pixels[i:i + 3] + b"\xff" for i in range(0, len(pixels), 3))
    return width, height, pixels
