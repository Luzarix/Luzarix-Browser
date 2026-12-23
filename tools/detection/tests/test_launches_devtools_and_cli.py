"""The control's switches, the DevTools WebSocket, and the command line."""

from __future__ import annotations

import base64
import hashlib
import json
import socket
import threading

import pytest

import check
import devtools
import launches
import own_service

HEADER = """
inline constexpr std::array<const char*, 2> kLaunchedOn = {
    "GlobalPrivacyControlApi",  // UniversalOptOutSettings / EnabledLaunch
    "OtherFeature",  // "quoted" comment
};
inline constexpr std::array<const char*, 1> kLaunchedOff = {
    "FencedFrames",  // FencedFramesDeprecation / DisabledLaunch
};
"""


def test_launch_switches_list_the_on_and_off_features():
    assert launches.launch_switches(HEADER) == [
        "--enable-features=GlobalPrivacyControlApi,OtherFeature", "--disable-features=FencedFrames"]


def test_launch_switches_reject_a_file_that_is_not_launches_h():
    with pytest.raises(ValueError, match="kLaunchedOn"):
        launches.launch_switches("// nothing")


def test_the_repository_header_gives_the_control_its_switches():
    switches = launches.control_switches(None)
    assert switches[0] == launches.FIELD_TRIAL_SWITCH
    assert any(switch.startswith("--enable-features=") for switch in switches)
    assert any(switch.startswith("--disable-features=") for switch in switches)


def test_a_frame_survives_encoding_for_every_length_class():
    for size in (0, 5, 125, 126, 300, 70000):
        payload = bytes(range(256)) * (size // 256 + 1)
        payload = payload[:size]
        wire = devtools.encode_frame(payload, key=b"\x01\x02\x03\x04")
        final, opcode, decoded, used = devtools.parse_frame(wire)
        assert (final, opcode, decoded, used) == (True, devtools.TEXT, payload, len(wire))


def test_an_incomplete_frame_is_not_parsed_yet():
    wire = devtools.encode_frame(b"x" * 300)
    assert devtools.parse_frame(wire[:1]) is None
    assert devtools.parse_frame(wire[:3]) is None
    assert devtools.parse_frame(wire[:-1]) is None


def serve_once(listener: socket.socket) -> None:
    """A DevTools-like server: handshake, then answers every request with its method name and an event first."""
    connection, _ = listener.accept()
    request = b""
    while b"\r\n\r\n" not in request:
        request += connection.recv(4096)
    key = next(line.split(b": ")[1] for line in request.split(b"\r\n") if line.lower().startswith(b"sec-websocket-key"))
    accept = base64.b64encode(hashlib.sha1(key + b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11").digest())
    connection.sendall(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
                       b"Sec-WebSocket-Accept: " + accept + b"\r\n\r\n")
    buffer = b""
    while True:
        frame = devtools.parse_frame(buffer)
        if frame is None:
            chunk = connection.recv(65536)
            if not chunk:
                return
            buffer += chunk
            continue
        _final, opcode, payload, used = frame
        buffer = buffer[used:]
        if opcode == devtools.CLOSE:
            return
        request_id = json.loads(payload)["id"]
        event = json.dumps({"method": "Page.frameNavigated", "params": {}}).encode()
        reply = json.dumps({"id": request_id, "result": {"result": {"value": "x" * 70000}}}).encode()
        # Server frames are not masked: build them by hand, the reply in two fragments.
        connection.sendall(b"\x81" + bytes([len(event)]) + event)
        half = len(reply) // 2
        connection.sendall(b"\x01\x7f" + len(reply[:half]).to_bytes(8, "big") + reply[:half])
        connection.sendall(b"\x80\x7f" + len(reply[half:]).to_bytes(8, "big") + reply[half:])


def test_devtools_calls_skip_events_and_join_fragments():
    listener = socket.socket()
    listener.bind(("127.0.0.1", 0))
    listener.listen(1)
    thread = threading.Thread(target=serve_once, args=(listener,), daemon=True)
    thread.start()
    page = devtools.Devtools(f"ws://127.0.0.1:{listener.getsockname()[1]}/devtools/page/1", timeout=10)
    try:
        assert page.evaluate("document.body.innerText") == "x" * 70000
        assert page.evaluate("1") == "x" * 70000
    finally:
        page.close()
        listener.close()
        thread.join(5)


def test_without_option_removes_both_spellings():
    argv = ["all", "--hidden", "run.log", "--out", "o", "--hidden=x.log"]
    assert check.without_option(argv, "--hidden") == ["all", "--out", "o"]


def test_options_fall_back_to_the_environment(monkeypatch):
    monkeypatch.setenv("LB_DETECTION_ENGINE_EXE", "engine/chrome.exe")
    monkeypatch.setenv("LB_DETECTION_CONTROL_EXE", "cft/chrome.exe")
    monkeypatch.delenv("LB_DETECTION_PIPE", raising=False)
    args = check.build_parser().parse_args(["all", "--out", "out"])
    assert (args.engine_exe, args.control_exe, args.pipe) == ("engine/chrome.exe", "cft/chrome.exe", check.DEFAULT_PIPE)


def test_a_missing_required_path_stops_with_the_name_of_the_option(monkeypatch):
    monkeypatch.delenv("LB_DETECTION_LBD", raising=False)
    monkeypatch.delenv("LB_LBD", raising=False)
    args = check.build_parser().parse_args(["engine", "--out", "out", "--engine-exe", "chrome.exe"])
    with pytest.raises(SystemExit, match="--lbd"):
        check.engine_settings(args)


def test_the_own_service_never_inherits_the_shells_service_variables(monkeypatch, tmp_path):
    monkeypatch.setenv("LB_API_ENDPOINT", "somebody-elses-endpoint")
    monkeypatch.setenv("LB_DATA_DIR", "somebody-elses-data")
    env = own_service.service_environment(tmp_path / "chrome.exe", "159.0.8154.58", "our-endpoint", tmp_path / "data")
    assert env["LB_API_ENDPOINT"] == "our-endpoint" and env["LB_DATA_DIR"] == str(tmp_path / "data")
    assert env["LB_ENGINE_VERSION"] == "159.0.8154.58"


def test_an_endpoint_nobody_listens_at_is_not_taken(tmp_path):
    assert not own_service.endpoint_taken(r"\\.\pipe\luzarix-detection-test-nobody-listens")
    assert not own_service.endpoint_taken(str(tmp_path / "none.sock"))
