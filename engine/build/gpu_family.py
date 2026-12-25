"""The GPU sets of cards nobody recorded: a set recorded on one card holds for the others of its architecture, which
differ in name, device number, memory and speed (ADR 0015). The service makes them when it reads its catalogue
(service/crates/logic/lb-catalog/src/family.rs); a unit test holds one of them against the catalogue."""

from __future__ import annotations

import copy
import re

CARD = re.compile(r", (?P<name>[^,]+?) \(0x(?P<number>[0-9A-Fa-f]{8})\)")


def slug(text: str) -> str:
    return "-".join(re.findall(r"[a-z0-9]+", text.lower()))


def sister(recorded: dict, family: dict, card: dict) -> dict:
    """The set of `card`, with the values of the `recorded` one of its architecture."""
    own = CARD.search(recorded["unmasked_renderer"])
    digits = card["device_id"].removeprefix("0x")
    made = copy.deepcopy(recorded)
    made["id"] = f"{slug(card['name'])}-{digits.lower()}{recorded['id'].removeprefix(slug(own['name']))}"
    made["source"] = {
        "origin": "derived",
        "reference": f"the values of {recorded['id']} (the same architecture, {family['architecture']}); the card: "
                     f"{family['id']}",
        "collected_at": family["source"]["collected_at"]}
    made["classes"] = [card["class"]]
    made["unmasked_renderer"] = recorded["unmasked_renderer"].replace(
        f"{own['name']} (0x{own['number']})", f"{card['name']} (0x{digits:0>8})")
    made["vram_mb"] = card["vram_mb"]
    return made


def with_sisters(sets: list[dict], families: list[dict]) -> list[dict]:
    """The recorded `sets` and those of the other cards of their architectures."""
    made = list(sets)
    for recorded in sets:
        own = CARD.search(recorded["unmasked_renderer"])
        if own is None or recorded["source"]["origin"] == "test":
            continue
        known = (own["name"], int(own["number"], 16))
        for family in families:
            cards = {(card["name"], int(card["device_id"], 16)): card for card in family["cards"]}
            if known in cards:
                made += [sister(recorded, family, card) for key, card in cards.items() if key != known]
                break
    return made
