"""Features Google switched for every Chrome of the pinned version through its field trials, which pages can see.

ungoogled-chromium applies no field-trial seed, so an engine without these launches differs from every Google Chrome
of its version (2026-12-19: fenced frames still exposed, navigator.globalPrivacyControl missing). This reads the public
stable Windows seed of the pinned milestone, keeps the studies that reach every desktop Chrome of the version (no
country, locale, hardware, enterprise, Google-group or layer filter) and their experiments of 99 % or more, and of
those the features pages can see: Blink's runtime features, the base features content maps onto them and the network
features a server sees in the handshake or in the request headers. It writes
`engine/src/luzarix/core/chrome/launches.h`, which the engine adds to its feature switches at start; `--check` says
whether the file still lists what the seed launches.

Usage: python engine/build/chrome_launches.py [--root <work root>] [--seed <file>] [--check]
"""

from __future__ import annotations

import argparse
import datetime
import re
import sys
import urllib.request
from pathlib import Path

import common

OUT = common.ENGINE / "src" / "luzarix" / "core" / "chrome" / "launches.h"
SEED_URL = "https://clientservices.googleapis.com/chrome-variations/seed?osname=win&channel=stable&milestone={}"
LAUNCH_SHARE = 0.99
# Base features of the network stack that change the TLS handshake or the headers of a request.
SERVER_VISIBLE = {"EnableTLS13EarlyData", "FrameAncestorsHeader", "FrameTopHeader", "SuppressTLS12FalseStart",
                  "TLSKeyExchangeECCPreferP384", "UseNewAlpsCodepointHttp2"}
STABLE, WINDOWS, DESKTOP, X86_64 = 3, 0, 0, 0
# Filter fields (components/variations/proto/study.proto) that narrow a study to part of the stable population.
AUDIENCE_FIELDS = {6: "locale", 8: "hardware_class", 9: "exclude_hardware_class", 10: "country",
                   11: "exclude_country", 12: "exclude_locale", 15: "is_low_end_device", 16: "min_os_version",
                   17: "max_os_version", 18: "is_enterprise", 19: "policy_restriction", 22: "google_group",
                   23: "exclude_google_group", 24: "hardware_manufacturer", 25: "exclude_hardware_manufacturer",
                   26: "enterprise_group", 27: "exclude_enterprise_group"}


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


def launches(seed: bytes, version: str) -> dict[str, tuple[bool, str]]:
    """Feature → (enabled, "study / experiment") of the launched experiments of studies that reach everyone."""
    found: dict[str, tuple[bool, str]] = {}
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
            for number, enabled in ((1, True), (2, False)):
                for name in association.get(number, []):
                    found[name.decode("utf-8")] = (enabled, source)
    return found


def web_visible(src: Path) -> set[str]:
    """Blink's runtime features (and their base features), those content maps onto them, and what servers see."""
    blink = (src / "third_party/blink/renderer/platform/runtime_enabled_features.json5").read_text(encoding="utf-8")
    names = set(re.findall(r'\bname:\s*"([A-Za-z0-9_]+)"', blink))
    names |= set(re.findall(r'\bbase_feature:\s*"([A-Za-z0-9_]+)"', blink))
    content = (src / "content/child/runtime_features.cc").read_text(encoding="utf-8")
    return names | SERVER_VISIBLE | {name[1:] for name in re.findall(r"features::(k[A-Za-z0-9_]+)", content)}


def header(found: dict[str, tuple[bool, str]], version: str, serial: str) -> str:
    def rows(enabled: bool) -> str:
        names = sorted(name for name, (on, _) in found.items() if on == enabled)
        return "".join(f'    "{name}",  // {found[name][1]}\n' for name in names)

    count_on = sum(1 for on, _ in found.values() if on)
    return (
        "// Copyright 2026 The Luzarix Browser Authors\n"
        "// SPDX-License-Identifier: Apache-2.0\n"
        f"// Generated by engine/build/chrome_launches.py from the stable Windows seed\n"
        f"// of Chrome {version.split('.')[0]} ({datetime.date.today().isoformat()}, serial {serial[:16]}). Do not edit.\n\n"
        "#ifndef LUZARIX_CORE_CHROME_LAUNCHES_H_\n#define LUZARIX_CORE_CHROME_LAUNCHES_H_\n\n"
        "#include <array>\n\nnamespace luzarix::core {\n\n"
        "// Features every Google Chrome of this version runs with, through a field\n"
        "// trial launched to everyone, that pages can see.\n"
        f"inline constexpr std::array<const char*, {count_on}> kLaunchedOn = {{\n{rows(True)}}};\n"
        f"inline constexpr std::array<const char*, {len(found) - count_on}> kLaunchedOff = {{\n{rows(False)}}};\n\n"
        "}  // namespace luzarix::core\n\n#endif  // LUZARIX_CORE_CHROME_LAUNCHES_H_\n")


def body(text_of_header: str) -> str:
    """The part of the header that the seed decides (the feature lists), without the date and serial line."""
    return text_of_header[text_of_header.index("#ifndef"):]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", help="engine work root (the Chromium tree names the web-visible features)")
    parser.add_argument("--seed", type=Path, help="a seed file instead of downloading the current one")
    parser.add_argument("--check", action="store_true", help="exit 1 when the header differs from the seed")
    args = parser.parse_args(argv)
    layout = common.layout_for(args.root)
    version = layout.version
    seed = args.seed.read_bytes() if args.seed else urllib.request.urlopen(
        SEED_URL.format(version.split(".")[0]), timeout=60).read()
    visible = web_visible(layout.src)
    found = {name: value for name, value in launches(seed, version).items() if name in visible}
    made = header(found, version, text(message(seed), 1))
    for name, (enabled, source) in sorted(found.items()):
        print(f"{'on ' if enabled else 'off'} {name}  ({source})")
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
