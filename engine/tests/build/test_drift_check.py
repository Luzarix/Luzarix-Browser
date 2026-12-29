"""The engine beside Google's Chrome: whose answers differ, what chance and known differences explain, and the client
hello."""

from __future__ import annotations

import json
import socket
import ssl

import chrome_for_testing
import client_hello
import drift_check
import drift_compare as dc
import drift_models
import drift_observe
import pytest
from drift_findings import FINGERPRINT


def visit(**answers) -> dc.Answers:
    """Answers of one visit, the same in two contexts."""
    return {path.replace("__", "/"): {"main": value, "shared": value} for path, value in answers.items()}


def paths(found) -> list[str]:
    return [difference.path for difference in found]


def test_versions_and_ports_are_no_difference():
    agent = "Mozilla/5.0 Chrome/{}.0.0.0 Safari"
    brands = '[{{"brand": "Chromium", "version": "{}"}}, "\\"Chromium\\";v=\\"{}\\""]'
    old, new = (dc.neutral(value, "159.0.8154.113", "50001") for value in (agent.format(159), brands.format(159, 159)))
    assert old == dc.neutral(agent.format(160), "160.0.8195.45", "50002")
    assert new == dc.neutral(brands.format(160, 160), "160.0.8195.45", "50002")
    assert dc.neutral("http://localhost:50001/a 159.0.8154.112", "159.0.8154.113", "50001") == \
        "http://localhost:<port>/a <version>"
    assert dc.neutral("159", "159.0.8154.113", "50001") == "159"   # may be a width


def test_what_differs_from_visit_to_visit_is_chance():
    chrome = [visit(a="1", rtt="50", clock="1", noise="7"), visit(a="1", rtt="100", clock="2", noise="7")]
    engine = [visit(a="2", rtt="100", clock="3", noise="8"), visit(a="2", rtt="100", clock="4", noise="9")]
    found = dc.differences(chrome, engine, [])
    # A value of the engine's that changes where Chrome's never does is no chance.
    assert paths(found) == ["a", "noise"] and found[0].contexts == ("main", "shared")


def test_what_is_measured_is_left_out_and_what_is_missing_is_told():
    found = dc.differences([visit(timers__now="1", kept="1")], [visit(timers__now="2")], ["timers*"])
    assert [(difference.path, difference.old, difference.new) for difference in found] == [("kept", "1", dc.ABSENT)]


def test_of_two_lists_only_the_difference_is_told():
    assert dc.told({'["a", "b"]'}, {'["a", "b", "c"]'}) == ('without "c"', '"c"')
    assert dc.told({'["a", "b"]'}, {'["b", "a"]'}) == ("the same", "in another order")
    assert dc.told({'["a"]'}, {'["b"]'}) == ('"a"', '"b"')
    assert "characters" in dc.told({"x" * 500}, {"y"})[0]


def test_a_known_difference_is_none_only_while_its_values_are_the_same():
    known = {"measured": [], "replaced": [], "differences": [
        {"path": "values/window/*", "chrome": "6*", "engine": "7*", "why": "w"}]}
    chrome, same, other = ([visit(values__window__innerHeight=value)] for value in ("633", "713", "690"))
    assert drift_check.judge(chrome, same, None, known) == []
    found = drift_check.judge(chrome, other, None, known)
    assert [(finding.kind, finding.name) for finding in found] == [("behaviour", "values window")]


def test_a_changed_chrome_counts_where_the_profile_has_a_value_of_its_own():
    known = {"measured": [], "differences": [], "replaced": ["webgl/*"]}
    before, now = [visit(webgl__renderer="A (B)", css="1")], [visit(webgl__renderer="A", css="2")]
    found = drift_check.judge(now, now, (before, now), known)
    assert [(finding.kind, finding.name, finding.lines) for finding in found] == [
        ("moved", "webgl", ("webgl/renderer: A (B) -> A [main, shared]",))]


def test_a_trace_is_what_only_the_profile_of_this_computer_answers_otherwise():
    known = {"measured": [], "differences": [], "traces": [{"path": "clock", "chrome": "*", "engine": "*", "why": "w"}]}
    chrome, engine, same = ([visit(a=a, b=b, clock=clock)] for a, b, clock in ("111", "211", "239"))
    found = drift_check.traces(chrome, engine, same, known)
    assert [(finding.kind, finding.lines) for finding in found] == [("trace", ("b: 1 -> 3 [main, shared]",))]


def chromes_window() -> dict:
    """What the probes of a window answer that a model is made of."""
    numbers = {"FRAGMENT/LOW_INT": [31, 30, 0]}
    view = {"parameters": {"RED_BITS": 8}, "extensions": ["A"], "precisions": numbers, "unmasked_vendor": "Google Inc.",
            "unmasked_renderer": "ANGLE (Card)"}
    return {
        "screen": {"width": 1920, "height": 1080, "avail_width": 1920, "avail_height": 1032, "dpr": 1.25,
                   "color_depth": 24},
        "media_queries": {"color_gamut": "p3", "dynamic_range": "high", "color_scheme": "light", "contrast": "more",
                          "reduced_motion": "reduce", "forced_colors": "none", "inverted_colors": None},
        "hardware": {"hardware_concurrency": 6, "device_memory": 32}, "touch": {"max_touch_points": 0},
        "battery": {"charging": False, "level": 0.57},
        "audio": {"output": {"sample_rate": 44100, "max_channel_count": 2}},
        "media_devices": {"counts": {"videoinput": 1, "audioinput": 0, "audiooutput": 1}},
        "locale": {"languages": ["de-DE", "de"]}, "timezone": {"zone": "Europe/Berlin"},
        "voices": {"voices": [{"name": "V", "lang": "de-DE", "local": True, "default": True, "uri": "V"}]},
        "webgl": {"webgl": view, "webgl2": None}, "webgpu": None,
        "answers": {"models": {"LanguageModel": "unavailable"}}}


def test_the_profile_of_this_computer_says_what_chrome_said():
    model = drift_models.twin(chromes_window())
    device = model["device"]
    assert (device["cpu"]["cores"], device["memory_gb"], device["battery"]) == (
        6, 32, {"level_percent": 57, "charging": False})
    assert device["screens"][0]["dpr"] == 1.25 and device["window"]["maximized"] and device["window"]["height"] == 1032
    assert device["theme"] == {"color_scheme": "light", "reduced_motion": True, "contrast": "more",
                               "forced_colors": False, "inverted_colors": False}
    assert device["media_devices"] == {"cameras": 1, "microphones": 0, "speakers": 1}
    assert model["gpu"]["webgl"]["shader_precision"] == {"FRAGMENT/LOW_INT": [31, 30, 0]}
    assert "webgpu" not in model["gpu"] and "webgl2" not in model["gpu"] and "vram_mb" not in model["gpu"]
    assert model["gpu"]["id"] == device["gpu"]["set"] and model["disabled_surfaces"] == []


def test_a_profile_with_chromes_own_values_keeps_only_the_name():
    kept = set(drift_models.COVERAGE) - set(drift_models.named()["disabled_surfaces"])
    assert kept == {"user_agent", "client_hints"}
    assert "eme" not in drift_models.named(films=True)["disabled_surfaces"]


def test_every_known_difference_says_why():
    known = json.loads((FINGERPRINT / "known.json").read_text(encoding="utf-8"))
    assert all(set(entry) == {"path", "chrome", "engine", "why"} for entry in known["differences"] + known["traces"])


def test_the_nearest_chrome_of_the_same_build_is_taken():
    listed = ["159.0.8154.33", "159.0.8154.112", "159.0.8154.114", "160.0.8195.19"]
    assert chrome_for_testing.nearest("159.0.8154.113", listed) == "159.0.8154.114"
    assert chrome_for_testing.nearest("159.0.8154.112", listed) == "159.0.8154.112"
    with pytest.raises(ValueError, match="no Chrome for Testing"):
        chrome_for_testing.nearest("161.0.1.1", listed)


def test_a_client_hello_is_read_field_by_field():
    ours, theirs = socket.socketpair()
    context = ssl.create_default_context()
    context.set_alpn_protocols(["h2", "http/1.1"])
    ours.setblocking(False)
    tls = context.wrap_socket(ours, server_hostname="localhost", do_handshake_on_connect=False)
    with pytest.raises(ssl.SSLWantReadError):
        tls.do_handshake()
    hello = client_hello.client_hello(theirs.recv(65536)[5:])
    theirs.close()
    tls.close()
    assert hello["extensions"]["0"] == "present" and hello["extensions"]["16"] == "000c02683208687474702f312e31"
    assert "0x0304" in hello["extensions"]["43"] and "0x1301" in hello["ciphers"]
    assert hello["extensions"]["51"][0].endswith("bytes") and hello["compression"] == "00"


def test_a_quic_hello_is_opened_with_the_keys_of_its_connection_id():
    # RFC 9001, appendix A: the keys a client with this connection id protects its first packet with.
    salt, prefix = client_hello.SALTS[b"\0\0\0\1"]
    extract = client_hello.hmac.HMAC(salt, client_hello.hashes.SHA256())
    extract.update(bytes.fromhex("8394c8f03e515708"))
    secret = client_hello.expand(extract.finalize(), b"client in", 32)
    assert client_hello.expand(secret, prefix + b"key", 16).hex() == "1f369613dd76d5467730efcbe3b1a22d"
    assert client_hello.expand(secret, prefix + b"hp", 16).hex() == "9f50449e04a0e810283a1e9933adedd2"


def test_the_pieces_of_a_hello_are_joined_when_all_are_there():
    message = b"\x01\x00\x00\x04abcd"
    assert client_hello.joined({4: b"abcd"}) is None and client_hello.joined({0: message[:6]}) is None
    assert client_hello.joined({6: b"cd", 0: message[:6]}) == message
    assert client_hello.transport_parameters(bytes.fromhex("0104800075300f0411223344")) == {"0x1": "30000",
                                                                                          "0xf": "4 bytes"}


def test_the_reserved_parameter_reads_the_same_whatever_its_id_and_length():
    # 27 + 31 * n are the reserved ids (RFC 9000, 18.1); Chrome draws one of them and up to 15 bytes for every hello.
    short, long = bytes.fromhex("1b01aa010480007530"), bytes.fromhex("3a03aabbcc010480007530")
    assert client_hello.transport_parameters(short) == client_hello.transport_parameters(long)
    assert client_hello.transport_parameters(short) == {"GREASE": "present", "0x1": "30000"}


def test_the_listener_takes_hellos_and_outlives_what_is_none():
    listener = drift_observe.Listener()
    port = listener.tcp.getsockname()[1]
    try:
        with socket.create_connection(("127.0.0.1", port)) as plain:
            plain.sendall(b"GET / HTTP/1.1\r\n\r\n")
        with socket.create_connection(("127.0.0.1", port)) as client, pytest.raises(OSError):
            ssl.create_default_context().wrap_socket(client, server_hostname="localhost")
        assert len(listener.hellos["tls"]) == 1 and not listener.enough()
    finally:
        listener.close()


def test_the_headers_of_a_page_keep_their_order_and_the_first_request_counts():
    requests = [{"path": "/page.html", "headers": {"host": "a", "accept": "b"}},
                {"path": "/page.html", "headers": {"host": "c"}}, {"path": "/favicon.ico", "headers": {"host": "a"}}]
    other = {"sec-fetch-site": "cross-site"}
    first = {"order": ["host", "accept"], "host": "a", "accept": "b"}
    assert drift_observe.headers_of([{"path": "/page.html", "headers": other}, *requests]) == {
        "page.html": first, "page.html from another site": {"order": ["sec-fetch-site"], **other}}


def test_a_probe_that_ran_out_of_time_says_nothing():
    contexts = {"main": {"answers": {"error": "timeout"}, "fonts": {"a": 1}}, "shared": {"answers": {"error": "other"}}}
    assert drift_observe.unanswered(contexts) == ["main/answers"]


def test_a_quic_hello_says_the_same_wherever_chrome_puts_the_reserved_version():
    early, late = "110c00000001da0a4aba00000001", "110c00000001000000016aca6a3a"
    said = client_hello.transport_parameters(bytes.fromhex(early))
    assert said == client_hello.transport_parameters(bytes.fromhex(late)) == {"0x11": "00000001 00000001 GREASE"}
