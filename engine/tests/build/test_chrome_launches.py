"""Chrome's field-trial launches: the seed's wire format, which studies reach every Chrome, the generated header."""

from __future__ import annotations

import chrome_launches as cl
import chrome_surface_check

VERSION = "159.0.8154.58"


def varint(value: int) -> bytes:
    out = b""
    while True:
        byte, value = value & 0x7F, value >> 7
        out += bytes([byte | (0x80 if value else 0)])
        if not value:
            return out


def field(number: int, value) -> bytes:
    if isinstance(value, int):
        return varint(number << 3) + varint(value)
    data = value.encode() if isinstance(value, str) else value
    return varint(number << 3 | 2) + varint(len(data)) + data


def experiment(name: str, weight: int, enable=(), disable=(), params=()) -> bytes:
    association = b"".join(field(1, f) for f in enable) + b"".join(field(2, f) for f in disable)
    return field(1, name) + field(2, weight) + (field(12, association) if association else b"") + b"".join(
        field(6, field(1, key) + field(2, value)) for key, value in params)


def study(name: str, experiments: list[bytes], filter_fields: bytes = b"", layer: bool = False) -> bytes:
    body = field(1, name) + b"".join(field(9, e) for e in experiments)
    body += field(10, filter_fields) if filter_fields else b""
    return body + (field(16, field(1, 7)) if layer else b"")


def seed(*studies: bytes) -> bytes:
    return field(1, "serial") + b"".join(field(2, s) for s in studies)


STABLE_WIN = field(4, 3) + field(5, 0) + field(2, "150.0.0.0")


def test_a_launch_to_everyone_is_found_with_its_study():
    data = seed(study("Launch", [experiment("EnabledLaunch", 100, enable=["A"], disable=["B"])], STABLE_WIN))
    assert cl.launches(data, VERSION) == {"A": cl.Launch(True, "Launch / EnabledLaunch"),
                                          "B": cl.Launch(False, "Launch / EnabledLaunch")}


def test_partial_audiences_and_small_arms_are_not_launches():
    half = study("Half", [experiment("On", 50, enable=["C"]), experiment("Off", 50, disable=["C"])], STABLE_WIN)
    country = study("Country", [experiment("On", 100, enable=["D"])], STABLE_WIN + field(10, "us"))
    layer = study("Layer", [experiment("On", 100, enable=["E"])], STABLE_WIN, layer=True)
    newer = study("Newer", [experiment("On", 100, enable=["F"])], field(4, 3) + field(2, "160.0.0.0"))
    beta = study("Beta", [experiment("On", 100, enable=["G"])], field(4, 2))
    mac = study("Mac", [experiment("On", 100, enable=["H"])], field(5, 1))
    google = study("Dogfood", [experiment("On", 100, enable=["I"])], STABLE_WIN + field(22, 12345))
    assert cl.launches(seed(half, country, layer, newer, beta, mac, google), VERSION) == {}


def test_packed_enum_lists_are_read():
    packed = field(4, bytes([2, 3])) + field(5, bytes([0, 1]))
    data = seed(study("Packed", [experiment("On", 1000, enable=["J"])], packed))
    assert cl.launches(data, VERSION) == {"J": cl.Launch(True, "Packed / On")}


def test_a_launch_keeps_its_parameters_and_only_where_it_switches_on():
    data = seed(study("Hints", [experiment("On", 100, enable=["K"], disable=["L"], params=[("hosts", "a.b,443")])]))
    found = cl.launches(data, VERSION)
    assert found == {"K": cl.Launch(True, "Hints / On", (("hosts", "a.b,443"),)), "L": cl.Launch(False, "Hints / On")}
    assert cl.entry("K", found["K"]) == "K:hosts/a%2Eb%2C443"
    assert cl.entry("L", found["L"]) == "L"


def test_network_features_count_where_they_differ_from_the_code():
    code = """BASE_FEATURE(kOffInCode, base::FEATURE_DISABLED_BY_DEFAULT);
BASE_FEATURE(kOnInCode,
             base::FEATURE_ENABLED_BY_DEFAULT);
BASE_FEATURE(kTuned, "Tuned", base::FEATURE_ENABLED_BY_DEFAULT);
"""
    on = cl.Launch(True, "S / E")
    found = {"OffInCode": on, "OnInCode": on, "Tuned": cl.Launch(True, "S / E", (("p", "1"),)),
             "NotOfTheNetwork": on}
    assert cl.server_visible(code, found) == {"OffInCode", "Tuned"}


def test_the_header_lists_both_states_and_checks_without_its_date():
    found = {"GlobalPrivacyControlApi": cl.Launch(True, "S / E"), "FencedFrames": cl.Launch(False, "T / D")}
    made = cl.header(found, VERSION, "serial-a")
    assert 'std::array<const char*, 1> kLaunchedOn = {\n    // S / E\n    "GlobalPrivacyControlApi",\n' in made
    assert '    // T / D\n    "FencedFrames",\n' in made
    assert cl.body(made) == cl.body(cl.header(found, VERSION, "serial-b"))


def test_a_long_entry_is_one_string_over_several_lines_and_the_surface_check_reads_it():
    found = {"Long": cl.Launch(True, "S / E", (("p", "x" * 150),)), "Short": cl.Launch(True, "S / E"),
             "Gone": cl.Launch(False, "T / D")}
    made = cl.header(found, VERSION, "serial")
    assert max(map(len, made.splitlines())) <= 80
    assert chrome_surface_check.switches_of(made) == [f"--enable-features=Long:p/{'x' * 150},Short",
                                                      "--disable-features=Gone"]
