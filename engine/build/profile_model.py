"""The model the engine gets (`lbc/1` "model") from what a person has of a profile: the model itself, the answer of
`profiles.get` (or a profile.json), or of `fingerprint.generate`. Catalogue sets are expanded from the service's own
catalogue files and `auto` values take the pinned or default ones, as the service does it
(service/crates/service/lb-service/src/runtime/model.rs and model_sets.rs)."""

from __future__ import annotations

import json
from pathlib import Path

import common
from gpu_family import with_sisters
from profile_keyboard import keyboard_of_language

CATALOG = common.ENGINE.parent / "service" / "crates" / "logic" / "lb-catalog" / "data"
# The network voices of desktop Google Chrome, in its order (model_sets.rs; a unit test compares the two lists).
NETWORK_VOICES = [
    ("Google Deutsch", "de-DE"), ("Google US English", "en-US"), ("Google UK English Female", "en-GB"),
    ("Google UK English Male", "en-GB"), ("Google español", "es-ES"), ("Google español de Estados Unidos", "es-US"),
    ("Google français", "fr-FR"), ("Google हिन्दी", "hi-IN"), ("Google Bahasa Indonesia", "id-ID"),
    ("Google italiano", "it-IT"), ("Google 日本語", "ja-JP"), ("Google 한국의", "ko-KR"),
    ("Google Nederlands", "nl-NL"), ("Google polski", "pl-PL"), ("Google português do Brasil", "pt-BR"),
    ("Google русский", "ru-RU"), ("Google\u00a0普通话（中国大陆）", "zh-CN"), ("Google\u00a0粤語（香港）", "zh-HK"),
    ("Google 國語（臺灣）", "zh-TW"),
]


def catalogue(root: Path = CATALOG) -> dict[str, list[dict]]:
    """Kind -> records of every catalogue file."""
    records: dict[str, list[dict]] = {}
    for path in sorted(root.glob("*/*.json")):
        document = json.loads(path.read_text(encoding="utf-8"))
        records.setdefault(document["kind"], []).extend(document["records"])
    return records


def find(records: list[dict], reference: dict) -> dict | None:
    return next((r for r in records
                 if r["id"] == reference.get("set") and r["version"] == reference.get("version")), None)


def font_families(sets: list[dict], device: dict) -> list[str]:
    """The font set's families (its includes first), then the user's own, without repeats."""
    chosen = find(sets, device.get("fonts") or {})
    families: list[str] = []
    if chosen:
        for include in chosen.get("includes", []):
            families += next(s for s in sets if s["id"] == include and s["version"] == 1)["families"]
        families += chosen.get("families", [])
    return list(dict.fromkeys(families + device.get("user_fonts", [])))


def voice_document(sets: list[dict], device: dict) -> dict:
    record = find(sets, device.get("voices") or {})
    if record is None:
        return {"set": device.get("voices")}
    voices = list(record["voices"])
    names = {voice["name"] for voice in voices}
    voices += [{"name": name, "lang": lang, "local_service": False, "default": False}
               for name, lang in NETWORK_VOICES if name not in names]
    return {**record, "voices": voices}


def keyboard_keys(layouts: list[dict], os_name: str, keyboard: str) -> dict | None:
    matching = [r for r in layouts if r["id"].startswith(f"{os_name}/") and keyboard in r["locales"]]
    return max(matching, key=lambda r: r["version"]) if matching else None


def chosen(value, resolved, default):
    """A profile value that may be "auto": itself, else what the service pinned, else the default."""
    return value if value not in (None, "auto") else resolved or default


def position(setting, resolved: dict | None) -> dict | None:
    if isinstance(setting, dict):
        return setting
    return None if setting == "block" else resolved


def quic_of(network: dict, resolved: dict) -> bool:
    """HTTP/3 is on unless it is switched off or the route carries no UDP."""
    on = resolved.get("quic")
    if on is None:
        on = (resolved.get("exit") or {}).get("udp", True)
    return network.get("quic", "auto") == "auto" and on


def settings_of(profile: dict, resolved: dict) -> dict:
    """The values of the model that come from the profile's locale and network settings."""
    locale, network = profile.get("locale") or {}, profile.get("network") or {}
    languages = chosen(locale.get("languages"), resolved.get("languages"), ["en-US", "en"])
    keyboard = chosen(profile["device"].get("keyboard"), resolved.get("keyboard"),
                      keyboard_of_language(languages[0]))
    exit_ = resolved.get("exit") or {}
    webrtc = chosen(network.get("webrtc"), None, "proxy_udp")
    out = {"languages": languages, "keyboard": keyboard, "webrtc": webrtc, "quic": quic_of(network, resolved),
           "timezone": chosen(locale.get("timezone"), resolved.get("timezone"), "UTC"),
           "behavior": profile.get("behavior") or {"input": "natural"}, "noise": profile["noise"]}
    # Like the service's model, which leaves empty lists out.
    disabled = (profile.get("diagnostics") or {}).get("disabled_surfaces")
    for name, values in (("public_ips", exit_.get("ips")), ("disabled_surfaces", disabled)):
        if values:
            out[name] = values
    where = position(locale.get("geolocation"), resolved.get("geolocation"))
    if where:
        out["geolocation"] = where
    return out


def expand(profile: dict, resolved: dict) -> dict:
    """The engine model of a profile (or of a generated device with its seed)."""
    records, device = catalogue(), profile["device"]
    settings = settings_of(profile, resolved)
    gpus = with_sisters(records.get("gpu_sets", []), records.get("gpu_cards", []))
    model = {"device": device,
             "gpu": find(gpus, device.get("gpu") or {}) or {"set": device.get("gpu")},
             "fonts": font_families(records.get("font_sets", []), device),
             "voices": voice_document(records.get("voice_sets", []), device), **settings}
    keys = keyboard_keys(records.get("keyboard_layouts", []), device["os"]["name"], settings["keyboard"])
    if keys:
        model["keyboard_keys"] = keys
    return model


def model_of(document: dict) -> dict:
    """The engine model behind any of the accepted documents."""
    if "device" in document and "timezone" in document and "gpu" in document:
        return document
    if "profile" in document:
        return expand(document["profile"], (document.get("state") or {}).get("resolved") or {})
    if "device" in document and "noise" in document:
        return expand(document, {})
    raise ValueError("neither a device model, nor a profile, nor a generated fingerprint")
