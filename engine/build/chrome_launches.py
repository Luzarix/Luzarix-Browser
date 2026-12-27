"""Features Google switched for every Chrome of the pinned version through its field trials, which sites can see.

ungoogled-chromium applies no field-trial seed, so an engine without these launches differs from every Google Chrome
of its version (2026-12-19: fenced frames still exposed, navigator.globalPrivacyControl missing). This reads the public
stable Windows seed of the pinned milestone, keeps the studies that reach every desktop Chrome of the version (no
country, locale, hardware, enterprise, Google-group or layer filter) and their experiments of 99 % or more, and of
those the features pages can see (Blink's runtime features and the base features content maps onto them) and those servers
can see (the network stack's, with their parameters). It writes `engine/src/luzarix/core/chrome/launches.h`, which the
engine adds to its feature switches at start; `--check` says whether the file still lists what the seed launches.
Three files of Chromium name those features: from the checked-out tree, or with `--remote` from Chromium's repository.

Usage: python engine/build/chrome_launches.py [--root <work root>] [--seed <file>] [--remote] [--check]
"""

from __future__ import annotations

import argparse
import datetime
import re
import sys
import urllib.parse
import urllib.request
from collections.abc import Callable
from pathlib import Path
from typing import NamedTuple

import common
from drift_tree import Tree

OUT = common.ENGINE / "src" / "luzarix" / "core" / "chrome" / "launches.h"
SEED_URL = "https://clientservices.googleapis.com/chrome-variations/seed?osname=win&channel=stable&milestone={}"
LAUNCH_SHARE = 0.99
STABLE, WINDOWS, DESKTOP, X86_64 = 3, 0, 0, 0
# Filter fields (components/variations/proto/study.proto) that narrow a study to part of the stable population.
AUDIENCE_FIELDS = {6: "locale", 8: "hardware_class", 9: "exclude_hardware_class", 10: "country",
                   11: "exclude_country", 12: "exclude_locale", 15: "is_low_end_device", 16: "min_os_version",
                   17: "max_os_version", 18: "is_enterprise", 19: "policy_restriction", 22: "google_group",
                   23: "exclude_google_group", 24: "hardware_manufacturer", 25: "exclude_hardware_manufacturer",
                   26: "enterprise_group", 27: "exclude_enterprise_group"}


class Launch(NamedTuple):
    enabled: bool
    source: str  # "study / experiment"
    params: tuple[tuple[str, str], ...] = ()


def varint(data: bytes, at: int) -> tuple[int, int]:
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if not byte & 0x80:
            return value, at


def message(data: bytes) -> dict[int, list]:
    """The fields of one protobuf message: number → values (varints as ints, everything else as bytes)."""
    fields: dict[int, list] = {}
    at = 0
    while at < len(data):
        key, at = varint(data, at)
        kind = key & 7
        if kind == 0:
            value, at = varint(data, at)
        elif kind == 2:
            size, at = varint(data, at)
            value, at = data[at:at + size], at + size
        elif kind in (1, 5):
            size = 8 if kind == 1 else 4
            value, at = data[at:at + size], at + size
        else:
            raise ValueError(f"unsupported wire type {kind}")
        fields.setdefault(key >> 3, []).append(value)
    return fields


def enums(values: list) -> list[int]:
    """A repeated enum field, written expanded (ints) or packed (bytes)."""
    out: list[int] = []
    for value in values:
        if isinstance(value, int):
            out.append(value)
        else:
            at = 0
            while at < len(value):
                item, at = varint(value, at)
                out.append(item)
    return out


def text(fields: dict[int, list], number: int) -> str:
    return fields[number][0].decode("utf-8") if number in fields else ""


def version_key(version: str) -> tuple[int, ...]:
    parts = [10**9 if part == "*" else int(part) for part in version.split(".")]
    return tuple(parts + [0] * (4 - len(parts)))


def reaches_everyone(study: dict[int, list], version: str) -> bool:
    """Whether a study applies to every stable desktop Chrome of `version` on 64-bit Windows."""
    if 16 in study:  # a member of a layer: a slice of the population
        return False
    flt = message(study[10][0]) if 10 in study else {}
    if any(number in flt for number in AUDIENCE_FIELDS):
        return False
    own = version_key(version)
    if text(flt, 2) and own < version_key(text(flt, 2)) or text(flt, 3) and own > version_key(text(flt, 3)):
        return False
    included = {4: STABLE, 5: WINDOWS, 7: DESKTOP, 20: X86_64}
    if any(number in flt and value not in enums(flt[number]) for number, value in included.items()):
        return False
    return not any(number in flt and value in enums(flt[number]) for number, value in {14: DESKTOP, 21: X86_64}.items())


def launches(seed: bytes, version: str) -> dict[str, Launch]:
    """Feature → what the launched experiments of studies that reach everyone make of it."""
    found: dict[str, Launch] = {}
    for raw in message(seed).get(2, []):
        study = message(raw)
        if not reaches_everyone(study, version):
            continue
        experiments = [message(e) for e in study.get(9, [])]
        total = sum((e.get(2) or [0])[0] for e in experiments) or 1
        for experiment in experiments:
            if (experiment.get(2) or [0])[0] / total < LAUNCH_SHARE or 12 not in experiment:
                continue
            association = message(experiment[12][0])
            source = f"{text(study, 1)} / {text(experiment, 1)}"
            params = tuple((text(p, 1), text(p, 2)) for p in map(message, experiment.get(6, [])))
            for number, enabled in ((1, True), (2, False)):
                for name in association.get(number, []):
                    found[name.decode("utf-8")] = Launch(enabled, source, params if enabled else ())
    return found


def web_visible(source: Callable[[str], str]) -> set[str]:
    """Blink's runtime features (and their base features) and the base features content maps onto them."""
    blink = source("third_party/blink/renderer/platform/runtime_enabled_features.json5")
    names = set(re.findall(r'\bname:\s*"([A-Za-z0-9_]+)"', blink))
    names |= set(re.findall(r'\bbase_feature:\s*"([A-Za-z0-9_]+)"', blink))
    content = source("content/child/runtime_features.cc")
    return names | {name[1:] for name in re.findall(r"features::(k[A-Za-z0-9_]+)", content)}


def server_visible(features: str, found: dict[str, Launch]) -> set[str]:
    """The launched features of the network stack (`features`: net/base/features.cc) that differ from its code."""
    declared = re.findall(r"BASE_FEATURE\(\s*k(\w+)\s*,\s*(?:\"\w+\"\s*,)?\s*base::FEATURE_(ENABLED|DISABLED)", features)
    return {name for name, state in declared if name in found
            and (found[name].enabled != (state == "ENABLED") or found[name].params)}


def entry(name: str, launch: Launch) -> str:
    """A feature as the switches name it: `Name` or `Name:param/value/param/value`, with escaped values."""
    def escaped(value: str) -> str:
        return urllib.parse.quote(value, safe="").replace(".", "%2E")

    pairs = "/".join(f"{escaped(key)}/{escaped(value)}" for key, value in launch.params)
    return f"{name}:{pairs}" if pairs else name


def header(found: dict[str, Launch], version: str, serial: str) -> str:
    def rows(enabled: bool) -> str:
        names = sorted(name for name, launch in found.items() if launch.enabled == enabled)
        return "".join(f"    // {found[name].source}\n{literal(entry(name, found[name]))}" for name in names)

    def literal(value: str) -> str:
        """One C++ string, over several lines of at most 80 characters where it is long."""
        parts = [value[at:at + 70] for at in range(0, len(value), 70)]
        return "\n".join(f'    "{part}"' for part in parts) + ",\n"

    count_on = sum(1 for launch in found.values() if launch.enabled)
    return (
        "// Copyright 2026 The Luzarix Browser Authors\n"
        "// SPDX-License-Identifier: Apache-2.0\n"
        f"// Generated by engine/build/chrome_launches.py from the stable Windows seed\n"
        f"// of Chrome {version.split('.')[0]} ({datetime.date.today().isoformat()}, serial {serial[:16]}). "
        "Do not edit.\n\n"
        "#ifndef LUZARIX_CORE_CHROME_LAUNCHES_H_\n#define LUZARIX_CORE_CHROME_LAUNCHES_H_\n\n"
        "#include <array>\n\nnamespace luzarix::core {\n\n"
        "// Features every Google Chrome of this version runs with, through a field\n"
        "// trial launched to everyone, that pages or servers can see; entries as in\n"
        "// --enable-features, some with parameters.\n"
        f"inline constexpr std::array<const char*, {count_on}> kLaunchedOn = {{\n{rows(True)}}};\n"
        f"inline constexpr std::array<const char*, {len(found) - count_on}> kLaunchedOff = {{\n{rows(False)}}};\n\n"
        "}  // namespace luzarix::core\n\n#endif  // LUZARIX_CORE_CHROME_LAUNCHES_H_\n")


def body(text_of_header: str) -> str:
    """The part of the header that the seed decides (the feature lists), without the date and serial line."""
    return text_of_header[text_of_header.index("#ifndef"):]


def listed(text_of_header: str) -> list[str]:
    """The features a written header names, as `on Name:param/value` or `off Name`."""
    found = []
    for state, part in zip(("on", "off"), re.split(r"\bkLaunchedO(?:n|ff)\b", text_of_header)[1:]):
        # An entry may be several literals; the last one of it has the comma (one inside is written %2C).
        rows = "".join(piece + end for piece, end in re.findall(r'"([^"]*)"(,?)', part))
        found += [f"{state} {name}" for name in rows.split(",") if name]
    return sorted(found)


def current_seed(version: str) -> bytes:
    return urllib.request.urlopen(SEED_URL.format(version.split(".")[0]), timeout=60).read()


def made_from(seed: bytes, version: str, source: Callable[[str], str]) -> str:
    """The header for what `seed` launches in Chrome `version`; `source` reads a file of its Chromium."""
    launched = launches(seed, version)
    visible = web_visible(source) | server_visible(source("net/base/features.cc"), launched)
    found = {name: launch for name, launch in launched.items() if name in visible}
    for name, launch in sorted(found.items()):
        print(f"{'on ' if launch.enabled else 'off'} {entry(name, launch)}  ({launch.source})")
    return header(found, version, text(message(seed), 1))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", help="engine work root (the Chromium tree names the web-visible features)")
    parser.add_argument("--seed", type=Path, help="a seed file instead of downloading the current one")
    parser.add_argument("--remote", action="store_true", help="read Chromium's files from its repository")
    parser.add_argument("--check", action="store_true", help="exit 1 when the header differs from the seed")
    args = parser.parse_args(argv)
    layout = common.layout_for(args.root)
    remote = Tree(layout.version, layout.root / "drift")

    def source(path: str) -> str:
        return (remote.text(path) or "") if args.remote else (layout.src / path).read_text(encoding="utf-8")

    made = made_from(args.seed.read_bytes() if args.seed else current_seed(layout.version), layout.version, source)
    if args.check:
        same = OUT.exists() and body(OUT.read_text(encoding="utf-8")) == body(made)
        print(f"{OUT.name}: {'current' if same else 'differs from the seed: run without --check'}")
        return 0 if same else 1
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(made, encoding="utf-8", newline="\n")
    print(f"{OUT.name}: written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
