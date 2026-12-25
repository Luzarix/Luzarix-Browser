"""The pure parts of the failure checks: what a process is for, and the proxy that goes away."""

from __future__ import annotations

import socket
import urllib.request

import pages
import proxy
import pytest
import roles


def test_a_process_is_named_by_its_command_line():
    network = "chrome.exe --type=utility --utility-sub-type=network.mojom.NetworkService --lang=de"
    assert roles.role(network) == "network.mojom.NetworkService"
    assert roles.role('"C:\\x\\chrome.exe" --type=gpu-process --field-trial=1') == "gpu-process"
    assert roles.role("chrome.exe --user-data-dir=x") == "browser"


def through(way: proxy.Proxy, port: int) -> bytes:
    with socket.create_connection(("127.0.0.1", way.port), 5) as client:
        client.sendall(b"\x05\x01\x00")
        assert proxy.read(client, 2) == b"\x05\x00"
        client.sendall(b"\x05\x01\x00\x03\x0c" + proxy.FAR.encode() + port.to_bytes(2, "big"))
        assert proxy.read(client, 10)[:2] == b"\x05\x00"
        client.sendall(b"GET /keys HTTP/1.0\r\n\r\n")
        return proxy.read(client, 15)


def test_the_proxy_goes_away_and_comes_back():
    with pages.Site() as site:
        way = proxy.Proxy()
        assert through(way, site.server.server_port) == b"HTTP/1.1 200 OK"
        early = socket.create_connection(("127.0.0.1", way.port), 5)   # connected before, asks for a site after
        way.down()
        with pytest.raises(OSError):
            early.sendall(b"\x05\x01\x00")
            proxy.read(early, 2)
        with pytest.raises(OSError):
            through(way, site.server.server_port)
        assert set(site.clients) == way.ports and len(way.ports) == 1
        way.up()
        assert through(way, site.server.server_port) == b"HTTP/1.1 200 OK"
        assert set(site.clients) == way.ports and len(way.ports) == 2
        with urllib.request.urlopen(site.url("/keys")):
            assert site.clients[-1] not in way.ports
