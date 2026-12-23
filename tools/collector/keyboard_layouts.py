"""Keyboard layouts of Windows → `lb-catalog/data/keyboard_layouts/windows.json`.

Reads the tables out of the layout libraries of this Windows (`kbd*.dll`, export `KbdLayerDescriptor`, structures of
the WDK's `kbd.h`), so nothing is installed and the computer's own input languages stay as they are. A layout belongs
to the locales Windows gives it to by default (`LOCALE_SKEYBOARDSTOINSTALL`; the languages with an IME name none, and
have the layout of their own language id).

`keys` is what `navigator.keyboard.getLayoutMap()` says in Chrome (`ui/events/keycodes/dom/dom_keyboard_layout_map_win.cc`),
`typing` what each key types: `vk` the Windows virtual key, `types` the characters plain, with Shift, with AltGr and
with both, `dead` the levels that only prepare an accent; its `dead` part says what an accent makes of the next one.

Usage: python tools/collector/keyboard_layouts.py --out <file> --date 2026-12-23 [--locales de-DE,sr-RS=sr-Cyrl-RS,...]
"""

from __future__ import annotations

import argparse
import ctypes
import json
import winreg
from pathlib import Path

# Scan codes of the writing keys, as Chromium's `kWritingSystemKeyDomCodes`.
CODES = {0x29: "Backquote", 0x0C: "Minus", 0x0D: "Equal", 0x1A: "BracketLeft", 0x1B: "BracketRight",
         0x2B: "Backslash", 0x27: "Semicolon", 0x28: "Quote", 0x33: "Comma", 0x34: "Period", 0x35: "Slash",
         0x56: "IntlBackslash", 0x73: "IntlRo", 0x7D: "IntlYen"}
CODES |= {0x02 + index: f"Digit{digit}" for index, digit in enumerate("1234567890")}
CODES |= {start + index: f"Key{letter}" for start, row in ((0x10, "QWERTYUIOP"), (0x1E, "ASDFGHJKL"), (0x2C, "ZXCVBNM"))
          for index, letter in enumerate(row)}
SHIFT, ALT_GRAPH = 1, 2 | 4
LEVELS = (0, SHIFT, ALT_GRAPH, SHIFT | ALT_GRAPH)
NONE, DEAD, LIGATURE, INVALID = 0xF000, 0xF001, 0xF002, 0x0F
LOCALE_SKEYBOARDSTOINSTALL = 0x5E
# Layouts that pick a library by the attached keyboard: the one of the locale's usual keyboard.
LIBRARY = {"kbdjpn.dll": "kbd106.dll", "kbdkor.dll": "kbd101a.dll"}
# What Chrome says of keys Windows gives no useful character: library -> code -> `getLayoutMap()` value.
CHROME_KEYS = {"kbd106.dll": {"Backquote": "半角/全角", "IntlYen": "¥"}, "kbd101a.dll": {"IntlBackslash": "₩"}}
# `lbp/1` keyboard = the locale Windows knows it by, when it differs. The first of a layout names its record.
LOCALES = """en-US en-AU en-CA en-ZA en-SG en-PH id-ID ms-MY en-GB en-IE en-IN de-DE de-AT de-CH fr-FR fr-BE nl-BE fr-CH
fr-CA nl-NL es-ES ca-ES es-MX es-AR es-CO es-CL es-PE es-US it-IT pt-BR pt-PT pl-PL cs-CZ sk-SK hu-HU ro-RO bg-BG el-GR
hr-HR sl-SI sr-RS=sr-Cyrl-RS sr-RS-latin=sr-Latn-RS sv-SE da-DK nb-NO fi-FI is-IS et-EE lv-LV lt-LT tr-TR uk-UA ru-RU
be-BY kk-KZ ka-GE az-AZ=az-Latn-AZ he-IL ar-SA ar-EG ar-AE th-TH vi-VN hi-IN ja-JP ko-KR zh-CN zh-TW zh-HK"""
LAYOUTS_KEY = r"SYSTEM\CurrentControlSet\Control\Keyboard Layouts"

Word, Byte, Pointer = ctypes.c_uint16, ctypes.c_uint8, ctypes.c_void_p


class Modifiers(ctypes.Structure):
    _fields_ = [("bits", Pointer), ("largest", Word), ("columns", Byte * 64)]


class CharTable(ctypes.Structure):
    _fields_ = [("rows", Pointer), ("columns", Byte), ("row_size", Byte)]


class DeadKey(ctypes.Structure):
    _fields_ = [("base", Word), ("accent", Word), ("composed", Word), ("flags", Word)]


class Tables(ctypes.Structure):
    _fields_ = [("modifiers", ctypes.POINTER(Modifiers)), ("chars", ctypes.POINTER(CharTable)),
                ("dead", ctypes.POINTER(DeadKey)), ("names", Pointer), ("names_ext", Pointer),
                ("names_dead", Pointer), ("scan_to_vk", ctypes.POINTER(Word)), ("scan_count", Byte)]


def tables_of(library: str) -> Tables:
    path = Path(winreg.ExpandEnvironmentStrings(r"%SystemRoot%\System32")) / library
    describe = ctypes.WinDLL(str(path)).KbdLayerDescriptor
    describe.restype = ctypes.POINTER(Tables)
    return describe().contents


def typed_by_key(tables: Tables) -> dict[int, list[tuple[int, bool] | None]]:
    """Virtual key → per level the character and whether the key is a dead one there."""
    columns = tables.modifiers.contents.columns
    largest = tables.modifiers.contents.largest
    keys: dict[int, list[tuple[int, bool] | None]] = {}
    at = 0
    while tables.chars[at].rows:
        table = tables.chars[at]
        address, at = table.rows, at + 1
        while vk := Byte.from_address(address).value:
            row = (Word * table.columns).from_address(address + 2)
            following = address + table.row_size
            has_dead = DEAD in list(row)
            dead = (Word * table.columns).from_address(following + 2) if has_dead else None
            levels: list[tuple[int, bool] | None] = []
            for state in LEVELS:
                column = columns[state] if state <= largest else INVALID
                char = row[column] if column < table.columns else NONE
                if char == DEAD and dead is not None:
                    levels.append((dead[column], True))
                else:
                    levels.append((char, False) if 0x20 <= char < NONE and char != 0x7F else None)
            keys.setdefault(vk, levels)
            address = following + (table.row_size if has_dead else 0)
    return keys


def compositions(tables: Tables) -> dict[str, dict[str, str]]:
    """Dead character → the character typed after it → what both give."""
    found: dict[str, dict[str, str]] = {}
    at = 0
    while tables.dead and (tables.dead[at].base or tables.dead[at].accent):
        entry, at = tables.dead[at], at + 1
        # A flag marks a composition that is a dead key again (chained ones): no person's layout needs them here.
        if not entry.flags & 1:
            found.setdefault(chr(entry.accent), {})[chr(entry.base)] = chr(entry.composed)
    return found


def typing(library: str) -> dict:
    tables = tables_of(library)
    chars = typed_by_key(tables)
    keys, used = {}, set()
    for scan, code in CODES.items():
        vk = tables.scan_to_vk[scan] & 0xFF if scan < tables.scan_count else 0
        levels = chars.get(vk)
        if not levels or not any(levels):
            continue
        while levels and levels[-1] is None:
            levels = levels[:-1]
        key: dict = {"vk": vk, "types": [chr(level[0]) if level else None for level in levels]}
        dead = [index for index, level in enumerate(levels) if level and level[1]]
        if dead:
            key["dead"] = dead
            used |= {key["types"][index] for index in dead}
        keys[code] = key
    made = {accent: pairs for accent, pairs in compositions(tables).items() if accent in used}
    return {"keys": dict(sorted(keys.items())), **({"dead": dict(sorted(made.items()))} if made else {})}


def default_layout(locale: str) -> str | None:
    """The KLID Windows installs first for a locale, else the one of its language id; None when it knows neither."""
    text = ctypes.create_unicode_buffer(512)
    if not ctypes.windll.kernel32.GetLocaleInfoEx(locale, LOCALE_SKEYBOARDSTOINSTALL, text, len(text)):
        return None
    for pair in text.value.split(";"):
        klid = pair.partition(":")[2]
        if len(klid) == 8 and "{" not in klid:
            return klid.lower()
    own = f"{ctypes.windll.kernel32.LocaleNameToLCID(locale, 0) & 0xFFFF:08x}"
    try:
        library_of(own)
    except FileNotFoundError:
        return None
    return own


def library_of(klid: str) -> tuple[str, str]:
    """The library and the name of a layout."""
    with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, rf"{LAYOUTS_KEY}\{klid}") as key:
        library = winreg.QueryValueEx(key, "Layout File")[0].lower()
        return LIBRARY.get(library, library), winreg.QueryValueEx(key, "Layout Text")[0]


def records(locales: list[str], date: str) -> tuple[list[dict], list[str]]:
    by_library: dict[str, tuple[str, str, list[str]]] = {}
    unknown = []
    for item in locales:
        locale, _, windows_name = item.partition("=")
        klid = default_layout(windows_name or locale)
        if klid:
            library, name = library_of(klid)
            by_library.setdefault(library, (klid, name, []))[2].append(locale)
        else:
            unknown.append(locale)
    found = []
    for library, (klid, name, users) in by_library.items():
        typed = typing(library)
        plain = {code: key["types"][0] for code, key in typed["keys"].items() if key["types"][0]}
        plain |= CHROME_KEYS.get(library, {})
        found.append({"id": f"windows/{users[0]}", "version": 1,
                      "source": {"origin": "public", "reference": f"Windows layout {name} ({klid}, {library})",
                                 "collected_at": date},
                      "locales": users, "keys": dict(sorted(plain.items())), "typing": typed})
    return found, unknown


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--locales", help="comma-separated (default: every locale of `LOCALES`)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--date", required=True, help="YYYY-MM-DD")
    args = parser.parse_args()
    locales = args.locales.split(",") if args.locales else LOCALES.split()
    found, unknown = records(locales, args.date)
    head = '{"format": "lb-catalog/1", "kind": "keyboard_layouts", "records": [\n'
    # One record a line: a layout is read by programs, and its difference by this tool's next run.
    lines = ",\n".join(json.dumps(record, ensure_ascii=False) for record in found)
    args.out.write_bytes(f"{head}{lines}\n]}}\n".encode())
    print(f"{len(found)} layouts for {len(locales)} locales; without one: {unknown or 'none'}")


if __name__ == "__main__":
    main()
