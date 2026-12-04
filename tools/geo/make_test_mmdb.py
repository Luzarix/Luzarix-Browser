"""Writes the GeoIP test database of `lb-geo` (MaxMind DB format 2.0, City layout, IPv6 tree with IPv4 at ::/96).

No dependencies. The networks are documentation ranges (RFC 5737, RFC 3849), so the file says nothing about real
addresses. Run from the repository root:

    python tools/geo/make_test_mmdb.py service/crates/io/lb-geo/tests/fixtures/city-test.mmdb
"""

import ipaddress
import struct
import sys

RECORD_SIZE = 24  # bits per record, two records per node

# network -> record (the fields lb-geo reads from DB-IP Lite City / GeoIP2 City)
NETWORKS = {
    "192.0.2.0/24": {
        "city": {"names": {"en": "Berlin"}},
        "country": {"iso_code": "DE", "names": {"en": "Germany"}},
        "location": {"latitude": 52.5244, "longitude": 13.4105, "accuracy_radius": 20},
    },
    "198.51.100.0/24": {
        "city": {"names": {"en": "Los Angeles"}},
        "country": {"iso_code": "US", "names": {"en": "United States"}},
        "location": {
            "latitude": 34.0522,
            "longitude": -118.2437,
            "accuracy_radius": 50,
            "time_zone": "America/Los_Angeles",
        },
    },
    "203.0.113.0/25": {
        "country": {"iso_code": "JP", "names": {"en": "Japan"}},
        "location": {"latitude": 35.69, "longitude": 139.69},
    },
    "2001:db8::/32": {
        "city": {"names": {"en": "Paris"}},
        "country": {"iso_code": "FR", "names": {"en": "France"}},
        "location": {"latitude": 48.8566, "longitude": 2.3522, "accuracy_radius": 10},
    },
}


def control(kind, size):
    """The control byte(s) of a field: type and size (extended types and long sizes included)."""
    head = []
    if size < 29:
        size_bits, extra = size, b""
    elif size < 285:
        size_bits, extra = 29, bytes([size - 29])
    elif size < 65821:
        size_bits, extra = 30, struct.pack(">H", size - 285)
    else:
        size_bits, extra = 31, struct.pack(">I", size - 65821)[1:]
    if kind <= 7:
        head.append(bytes([(kind << 5) | size_bits]))
    else:
        head.append(bytes([size_bits]))
        head.append(bytes([kind - 7]))
    return b"".join(head) + extra


class Typed:
    """An unsigned integer of a fixed MaxMind DB type (the metadata needs exact types)."""

    KINDS = {"u16": 5, "u32": 6, "u64": 9}

    def __init__(self, kind, value):
        self.kind, self.value = Typed.KINDS[kind], value


def encode(value):
    if isinstance(value, Typed):
        data = value.value.to_bytes((value.value.bit_length() + 7) // 8, "big") if value.value else b""
        return control(value.kind, len(data)) + data
    if isinstance(value, bool):
        return control(14, 1 if value else 0)
    if isinstance(value, str):
        data = value.encode("utf-8")
        return control(2, len(data)) + data
    if isinstance(value, float):
        return control(3, 8) + struct.pack(">d", value)
    if isinstance(value, int):
        data = value.to_bytes(max(1, (value.bit_length() + 7) // 8), "big") if value else b""
        kind = 5 if value < 1 << 16 else 6 if value < 1 << 32 else 9
        return control(kind, len(data)) + data
    if isinstance(value, list):
        return control(11, len(value)) + b"".join(encode(v) for v in value)
    if isinstance(value, dict):
        return control(7, len(value)) + b"".join(encode(k) + encode(v) for k, v in value.items())
    raise TypeError(value)


def bits_of(network):
    """The network's prefix as bits of a 128-bit address (IPv4 networks under ::/96)."""
    net = ipaddress.ip_network(network)
    if net.version == 4:
        address, length = int(net.network_address), 96 + net.prefixlen
    else:
        address, length = int(net.network_address), net.prefixlen
    return [(address >> (127 - i)) & 1 for i in range(length)]


def build():
    data_section = b""
    offsets = {}
    for network, record in NETWORKS.items():
        offsets[network] = len(data_section)
        data_section += encode(record)
    # the tree: nodes as [left, right] where an entry is a node index, ("data", offset) or None
    nodes = [[None, None]]
    for network in NETWORKS:
        bits = bits_of(network)
        node = 0
        for depth, bit in enumerate(bits):
            if depth == len(bits) - 1:
                nodes[node][bit] = ("data", offsets[network])
            else:
                if nodes[node][bit] is None:
                    nodes.append([None, None])
                    nodes[node][bit] = len(nodes) - 1
                node = nodes[node][bit]
    count = len(nodes)

    def record(entry):
        if entry is None:
            return count
        if isinstance(entry, tuple):
            return count + 16 + entry[1]
        return entry

    tree = b"".join(
        record(left).to_bytes(3, "big") + record(right).to_bytes(3, "big") for left, right in nodes
    )
    metadata = {
        "binary_format_major_version": Typed("u16", 2),
        "binary_format_minor_version": Typed("u16", 0),
        "build_epoch": Typed("u64", 1764806400),
        "database_type": "lb-geo-test-City",
        "description": {"en": "lb-geo test database (documentation address ranges)"},
        "ip_version": Typed("u16", 6),
        "languages": ["en"],
        "node_count": Typed("u32", count),
        "record_size": Typed("u16", RECORD_SIZE),
    }
    return tree + bytes(16) + data_section + b"\xab\xcd\xefMaxMind.com" + encode(metadata)


if __name__ == "__main__":
    with open(sys.argv[1], "wb") as out:
        out.write(build())
