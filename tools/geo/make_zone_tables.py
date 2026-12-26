"""Writes the time zone tables of `lb-geo`: which zone a place is in, and the name Chrome on Windows gives it.

- `zones.txt`: `country<TAB>name<TAB>every zone name that stands for it`. The first line of a country is the zone of most
  of its people. Windows keeps a time zone of its own and Chrome (ICU) turns it into one name per country
  (`windowsZones`), so a computer in Büsingen says `Europe/Berlin` and one in Kolkata `Asia/Calcutta`.
- `cities.txt`: `country<TAB>name<TAB>places` of the countries with more than one such name: the cities of GeoNames,
  each as latitude and longitude in hundredths of a degree.

A city counts only with a zone of its own country (`zone.tab` beside this file): a town across a line of control has the
clock of the other side in GeoNames, an address of the country has not.

Usage: python tools/geo/make_zone_tables.py <cities5000.zip> <ICU source/data/misc folder> [<data folder of lb-geo>]
Sources: https://download.geonames.org/export/dump/ (CC BY 4.0), `third_party/icu` of the engine's Chromium, IANA tzdata.
"""

from __future__ import annotations

import re
import sys
import zipfile
from collections import defaultdict
from pathlib import Path

DATA = Path(__file__).resolve().parents[2] / "service/crates/io/lb-geo/data"
OFFICIAL = Path(__file__).with_name("zone.tab")
ANYWHERE = "001"   # ICU's entry for the countries a Windows zone does not list


def windows_zones(folder: Path) -> dict[str, dict[str, list[str]]]:
    """Windows zone -> country -> zone names; the first is the one ICU answers with."""
    text = (folder / "windowsZones.txt").read_text(encoding="utf-8-sig")
    found = {}
    for zone, body in re.findall(r'^ {8}"([^"]+)"\{(.*?)^ {8}\}', text, re.S | re.M):
        rows = re.findall(r'^ {12}"?(\w+)"?\{((?:\s*"[^"]*")+)\s*\}', body, re.S | re.M)
        found[zone] = {country: "".join(re.findall(r'"([^"]*)"', names)).split() for country, names in rows}
    return found


def aliases(folder: Path) -> dict[str, str]:
    """Every other name of a zone -> the name ICU uses."""
    text = (folder / "timezoneTypes.txt").read_text(encoding="utf-8-sig")
    body = text[text.index("typeAlias{"):text.index("typeMap{")]
    return {name.replace(":", "/"): known for name, known in re.findall(r'"([^"]+)"\{"([^"]+)"\}', body)}


def cities(archive: Path):
    """Country, latitude, longitude, people and zone of every city."""
    with zipfile.ZipFile(archive) as packed:
        text = packed.read(f"{archive.stem}.txt").decode("utf-8")
    for line in text.splitlines():
        column = line.split("\t")
        yield column[8], float(column[4]), float(column[5]), int(column[14] or 0), column[17]


class Names:
    """What Chrome on Windows calls the zone of a computer in a country."""

    def __init__(self, folder: Path):
        self.windows, self.known = windows_zones(folder), aliases(folder)
        self.zone_of = {}
        for zone, countries in self.windows.items():
            for country, names in countries.items():
                self.zone_of |= {(country, name): zone for name in names}
                self.zone_of |= {(ANYWHERE, name): zone for name in names if country != "ZZ"}

    def shown(self, country: str, name: str) -> str:
        name = self.known.get(name, name)
        zone = self.zone_of.get((country, name)) or self.zone_of.get((ANYWHERE, name))
        if zone is None:
            return name
        return (self.windows[zone].get(country) or self.windows[zone][ANYWHERE])[0]


def official() -> list[tuple[str, str]]:
    """Country and zone of every row of `zone.tab`."""
    rows = [line.split("\t") for line in OFFICIAL.read_text(encoding="utf-8").splitlines() if not line.startswith("#")]
    return [(row[0], row[2]) for row in rows if len(row) > 2]


def tables(names: Names, places: list[tuple]) -> tuple[list[str], list[str]]:
    """The lines of `zones.txt` and `cities.txt`."""
    people, spots, called = defaultdict(int), defaultdict(set), defaultdict(set)
    for country, zone in official():
        called[country, names.shown(country, zone)].add(zone)
    for country, latitude, longitude, count, zone in places:
        shown = names.shown(country, zone)
        if (country, shown) not in called:
            continue
        people[country, shown] += count
        spots[country, shown].add((round(latitude * 100), round(longitude * 100)))
        called[country, shown].add(zone)
    for country, name in names.zone_of:
        if (country, names.shown(country, name)) in called:
            called[country, names.shown(country, name)].add(name)
    for country, shown in called:
        own = called[country, shown] | {shown}
        called[country, shown] = own | {other for other, known in names.known.items() if known in own}
    order = sorted(called, key=lambda key: (key[0], -people[key], key[1]))
    several = {country for country, _ in order if sum(key[0] == country and key in spots for key in order) > 1}
    zones = [f"{country}\t{shown}\t{' '.join(sorted(called[country, shown]))}" for country, shown in order]
    near = [f"{key[0]}\t{key[1]}\t{' '.join(f'{a},{b}' for a, b in sorted(spots[key]))}"
            for key in order if key[0] in several and key in spots]
    return zones, near


def main() -> None:
    archive, folder = Path(sys.argv[1]), Path(sys.argv[2])
    out = Path(sys.argv[3]) if len(sys.argv) > 3 else DATA
    zones, near = tables(Names(folder), list(cities(archive)))
    source = "# Made by tools/geo/make_zone_tables.py; sources and licences in NOTICE.\n"
    for name, lines in (("zones.txt", zones), ("cities.txt", near)):
        (out / name).write_bytes((source + "\n".join(lines) + "\n").encode())
        print(f"{name}: {len(lines)} lines, {(out / name).stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
