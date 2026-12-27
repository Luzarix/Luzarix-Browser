"""What pages can call, compared between two Chromium versions (`drift_sources.py`), from Chromium's own lists:

- the listings its tests keep of everything a stable Chrome exposes, in windows, workers and worklets, with the CSS
  properties and permission policy features (`virtual/stable/…/webexposed`);
- the dictionaries and enumerations of its interface definitions, which those listings leave out: the fields of an
  answer (`GPUAdapterInfo`, `getHighEntropyValues()`) and the names a page may ask for (permissions, client hints);
- the switches of web features (`runtime_enabled_features.json5`).
"""

from __future__ import annotations

import re
from concurrent.futures import ThreadPoolExecutor

from drift_findings import Finding
from drift_tree import Tree

TESTS = "third_party/blink/web_tests/"
LISTINGS = (TESTS + "virtual/stable", TESTS + "platform/win/virtual/stable")
# Every element with the properties it has: the same changes as in the listing of interfaces, once per element.
REPEATED = "element-instance-property-listing"
DEFINITIONS = ("third_party/blink/renderer/core", "third_party/blink/renderer/modules")
FEATURES = "third_party/blink/renderer/platform/runtime_enabled_features.json5"
COMMENTS = re.compile(r"/\*.*?\*/|//[^\n]*", re.DOTALL)
# Notes to the bindings and the usage counters: nothing a page can tell.
NOTES = re.compile(r"\b(CallWith|MeasureAs|Measure|HighEntropy|LogActivity|LogAllWorlds|RuntimeCallStatsCounter|"
                   r"ImplementedAs|NoAllocDirectCall|Affects|DeprecateAs)\b(\s*=\s*(\([^)]*\)|\"[^\"]*\"|\w+))?\s*,?")
DEFINITION = re.compile(r"(?:\[(?P<notes>[^\]]*)\]\s*)?(?:partial\s+)?(?P<kind>dictionary|enum)\s+(?P<name>\w+)"
                        r"[^{;]*\{(?P<body>[^}]*)\}")
SWITCH = re.compile(r"\bRuntimeEnabled\s*=\s*(\w+)")
EMPTY = re.compile(r"^\[[\s,]*\]\s*")


def members(listing: str) -> dict[str, set[str]]:
    """Interface (or heading) → its members; a flat list has headings only."""
    found: dict[str, set[str]] = {}
    current: set[str] = set()
    for line in listing.splitlines():
        line = line.replace("[Worker] ", "", 1)
        if not line.strip() or line.startswith(("PASS", "TEST COMPLETE", "This test", "On success", "[INTERFACES]")):
            continue
        if line[0].isspace():
            current.add(line.strip())
            continue
        heading, _, parent = line.strip().partition(" : ")
        current = found.setdefault(heading, set())
        if parent:
            current.add(f"is a {parent}")
    return found


def listed_changes(old: str, new: str) -> dict[str, list[str]]:
    """Heading → what it lost and gained."""
    before, after = members(old), members(new)
    changes = {}
    for heading in sorted(before.keys() | after.keys()):
        gone, came = before.get(heading), after.get(heading)
        lines = [f"- {heading}"] if came is None else [f"+ {heading}"] if gone is None else []
        lines += [f"-   {member}" for member in sorted((gone or set()) - (came or set()))]
        lines += [f"+   {member}" for member in sorted((came or set()) - (gone or set()))]
        if lines:
            changes[heading] = lines
    return changes


def exposed(old: Tree, new: Tree) -> list[Finding]:
    """A finding per interface that changed, whatever the kinds of pages and workers, and one per flat list."""
    before, after = ({path: blob for folder in LISTINGS for path, blob in tree.listing(folder).items()
                      if path.endswith("-expected.txt") and REPEATED not in path} for tree in (old, new))
    if not after:
        raise ValueError(f"Chromium {new.version} keeps its listings elsewhere: {LISTINGS}")
    paths = [path for path in sorted(before.keys() | after.keys()) if before.get(path) != after.get(path)]
    texts = [tree.texts(paths) for tree in (old, new)]
    interfaces: dict[str, list[str]] = {}
    findings = []
    for path in paths:
        name = path.rsplit("/", 1)[1].removesuffix("-expected.txt")
        changes = listed_changes(*(text[path] or "" for text in texts))
        if not name.startswith("global-interface-listing"):
            if changes:
                findings.append(Finding("listing", name, tuple(line for lines in changes.values() for line in lines)))
            continue
        where = name.removeprefix("global-interface-listing").strip("-") or "window"
        for heading, lines in changes.items():
            key = "global object" if heading == "[GLOBAL OBJECT]" else heading.split()[-1]
            interfaces.setdefault(key, []).extend([f"{where}:", *lines])
    return [Finding("api", name, tuple(lines)) for name, lines in sorted(interfaces.items())] + findings


def switches(text: str) -> dict[str, str]:
    """Runtime feature → its state on Windows (`stable`, `experimental`, `test`, or `-`)."""
    text = COMMENTS.sub("", text)
    found = {}
    for block in blocks(text[text.index("data:"):]):
        name = re.search(r'\bname:\s*"([^"]+)"', block)
        status = re.search(r'\bstatus:\s*(\{[^}]*\}|"[^"]*")', block)
        if not name:
            continue
        value = status[1] if status else '""'
        if value.startswith("{"):
            own = re.search(r'"Win":\s*("[^"]*")', value) or re.search(r'"default":\s*("[^"]*")', value)
            value = own[1] if own else '""'
        found[name[1]] = value.strip('"') or "-"
    return found


def blocks(text: str) -> list[str]:
    """The outermost `{…}` of `text`."""
    found, depth, start = [], 0, 0
    for at, char in enumerate(text):
        if char == "{":
            start = start if depth else at
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                found.append(text[start:at + 1])
    return found


def features(old: Tree, new: Tree) -> list[Finding]:
    """The web features that became part of a stable Chrome or left it, as one finding."""
    before, after = (switches(tree.text(FEATURES) or "data:") for tree in (old, new))
    if not after:
        raise ValueError(f"Chromium {new.version} keeps its feature switches elsewhere: {FEATURES}")
    lines = [f"{'+' if after.get(name) == 'stable' else '-'} {name}: "
             f"{before.get(name, 'not there')} -> {after.get(name, 'not there')}"
             for name in sorted(before.keys() | after.keys())
             if (before.get(name) == "stable") != (after.get(name) == "stable")]
    return [Finding("features", "web features of a stable Chrome", tuple(lines),
                    "A switch that is only gone was mostly taken out after it had been on for long.")] if lines else []


def definitions(text: str, stable: set[str]) -> dict[str, set[str]]:
    """Dictionary or enumeration → its members a stable Chrome has."""
    text = NOTES.sub("", COMMENTS.sub("", text))
    found: dict[str, set[str]] = {}
    for match in DEFINITION.finditer(text):
        if hidden(match["notes"] or "", stable):
            continue
        separator = "," if match["kind"] == "enum" else ";"
        parts = (re.sub(r"\s+", " ", part).strip() for part in match["body"].split(separator))
        kept = {EMPTY.sub("", SWITCH.sub("", part)) for part in parts if part and not hidden(part, stable)}
        found.setdefault(f"{match['kind']} {match['name']}", set()).update(kept)
    return found


def hidden(notes: str, stable: set[str]) -> bool:
    return any(name not in stable for name in SWITCH.findall(notes))


def dictionaries(old: Tree, new: Tree) -> list[Finding]:
    """A finding per dictionary or enumeration that changed for a stable Chrome."""
    sides = []
    with ThreadPoolExecutor(2 * len(DEFINITIONS)) as pool:   # an archive takes a while to come
        list(pool.map(lambda job: job[0].folder(job[1], ".idl"), [(t, f) for t in (old, new) for f in DEFINITIONS]))
    for tree in (old, new):
        stable = {name for name, state in switches(tree.text(FEATURES) or "data:").items() if state == "stable"}
        side: dict[str, set[str]] = {}
        # Every file, not only the changed ones: a switch that became stable changes none of them.
        for path, text in (item for folder in DEFINITIONS for item in tree.folder(folder, ".idl").items()):
            for name, parts in definitions(text, stable).items() if "/testing/" not in path else ():
                side.setdefault(name, set()).update(parts)
        sides.append(side)
    before, after = sides
    findings = []
    for name in sorted(before.keys() | after.keys()):
        gone, came = before.get(name, set()), after.get(name, set())
        lines = [f"- {part}" for part in sorted(gone - came)] + [f"+ {part}" for part in sorted(came - gone)]
        if lines:
            findings.append(Finding("definition", name, tuple(lines)))
    return findings
