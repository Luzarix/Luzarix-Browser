"""Readings of Chinese and Japanese characters → `lb-humanize/data/readings/{chinese,japanese}.json`.

What a person types into an input method to get a character: its Mandarin syllable (`zhōng`) or its Japanese readings
in hiragana, the borrowed one (on) first. Taken from the Unicode Han Database, `Unihan.zip` of
https://www.unicode.org/Public/17.0.0/ucd/. Chinese: the characters of the Table of General Standard Chinese
Characters and Big5's frequently used ones; Japanese: the jōyō and jinmeiyō kanji.

Usage: python tools/collector/readings.py <Unihan.zip> --out <folder>
"""

from __future__ import annotations

import argparse
import json
import re
import zipfile
from pathlib import Path

SOURCE = "Unicode Han Database, Unicode 17.0.0 (Unihan.zip)"
BIG5_FREQUENT = range(0xA440, 0xC67F)
KATAKANA = re.compile("[ァ-ヶー]+")
KUN_READINGS = 4


def values(archive: zipfile.ZipFile, name: str, *fields: str) -> dict[str, dict[str, str]]:
    """field -> character -> value of the Unihan file `name`."""
    out: dict[str, dict[str, str]] = {field: {} for field in fields}
    for line in archive.read(name).decode("utf-8").splitlines():
        parts = line.split("\t")
        if len(parts) == 3 and parts[1] in out:
            out[parts[1]][chr(int(parts[0][2:], 16))] = parts[2]
    return out


def hiragana(reading: str) -> str:
    return "".join(chr(ord(c) - 0x60) if "ァ" <= c <= "ヶ" else c for c in reading)


def chinese(readings: dict, mappings: dict) -> dict[str, str]:
    """Syllable with its tone mark -> the characters read so."""
    frequent = {c for c, code in mappings["kBigFive"].items() if int(code[:4], 16) in BIG5_FREQUENT}
    syllables: dict[str, str] = {}
    for character in sorted(set(mappings["kTGH"]) | frequent):
        used = readings["kHanyuPinlu"].get(character, "").split("(")[0]
        syllable = used if len(used) > 1 else readings["kMandarin"].get(character, "").split(" ")[0]
        if syllable:
            syllables[syllable] = syllables.get(syllable, "") + character
    return dict(sorted(syllables.items()))


def japanese(readings: dict, mappings: dict) -> dict[str, str]:
    """Kanji -> its readings, the on reading first."""
    out = {}
    for character in sorted(set(mappings["kJoyoKanji"]) | set(mappings["kJinmeiyoKanji"])):
        known = readings["kJapanese"].get(character, "").split(" ")
        on = [reading for reading in known if KATAKANA.fullmatch(reading)][:1]
        kun = [reading for reading in known if reading and not KATAKANA.fullmatch(reading)][:KUN_READINGS]
        if on or kun:
            out[character] = " ".join(hiragana(reading) for reading in on + kun)
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("unihan", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    with zipfile.ZipFile(args.unihan) as archive:
        readings = values(archive, "Unihan_Readings.txt", "kMandarin", "kHanyuPinlu", "kJapanese")
        mappings = values(archive, "Unihan_OtherMappings.txt", "kTGH", "kBigFive", "kJoyoKanji", "kJinmeiyoKanji")
    args.out.mkdir(parents=True, exist_ok=True)
    for name, table in (("chinese", chinese(readings, mappings)), ("japanese", japanese(readings, mappings))):
        text = json.dumps({"source": SOURCE, "readings": table}, ensure_ascii=False, indent=1) + "\n"
        (args.out / f"{name}.json").write_bytes(text.encode("utf-8"))
        print(name, len(table), "entries", len(text.encode("utf-8")), "bytes")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
