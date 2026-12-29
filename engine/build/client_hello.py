"""What a browser tells a server before the first request: the fields of its TLS client hello, over TCP and in the first
datagrams of QUIC (RFC 8446, 9000, 9001, 9369). Values that are random by design are kept as their length only, or as
"present" where the length is random too; the order of the extensions is random in Chrome, so they are sorted.
"""

from __future__ import annotations

import re
import struct
from dataclasses import dataclass, field

from cryptography.hazmat.primitives import hashes, hmac
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from cryptography.hazmat.primitives.kdf.hkdf import HKDFExpand

GREASE = {0x0A0A + 0x1010 * n for n in range(16)}
SERVER_NAME, GROUPS, ALGORITHMS, PADDING, TICKET, PRE_SHARED, VERSIONS, KEY_SHARE, QUIC, ECH = (
    0, 10, 13, 21, 35, 41, 43, 51, 57, 0xFE0D)
# QUIC version → the salt of its first keys and the prefix of their labels.
SALTS = {b"\0\0\0\1": (bytes.fromhex("38762cf7f55934b34d179ae6a4c80cadccbb7f0a"), b"quic "),
         bytes.fromhex("6b3343cf"): (bytes.fromhex("0dede3def700a6db819381be6e269dcbf9bd2ed9"), b"quicv2 ")}
RANDOM_PARAMETERS = (0x00, 0x0F)   # connection ids
VERSION_INFORMATION = 0x11


def shown(value: int) -> str:
    return "GREASE" if value in GREASE else f"0x{value:04x}"


def pairs(data: bytes) -> list[str]:
    return [shown(value) for value in struct.unpack(f">{len(data) // 2}H", data)]


def number(data: bytes, at: int) -> tuple[int, int]:
    """A QUIC variable-length integer and where the next field begins."""
    size = 1 << (data[at] >> 6)
    return int.from_bytes(data[at:at + size], "big") & ((1 << (8 * size - 2)) - 1), at + size


def transport_parameters(data: bytes) -> dict[str, str]:
    found, at = {}, 0
    while at < len(data):
        key, at = number(data, at)
        size, at = number(data, at)
        value, at = data[at:at + size], at + size
        if key % 31 == 27:   # reserved, to keep servers used to unknown ones: Chrome draws its id and its length
            found["GREASE"] = "present"
        elif key == VERSION_INFORMATION:   # Chrome puts one reserved version at a place it draws
            versions = [f"{part:08x}" for (part,) in struct.iter_unpack(">I", value)]
            found[hex(key)] = " ".join([versions[0], *sorted("GREASE" if re.fullmatch("(.a){4}", part) else part
                                                               for part in versions[1:])])
        elif key in RANDOM_PARAMETERS:
            found[hex(key)] = f"{size} bytes"
        else:
            plain = value and len(value) == 1 << (value[0] >> 6)
            found[hex(key)] = str(number(value, 0)[0]) if plain else value.hex()
    return found


def extension(kind: int, data: bytes) -> object:
    if kind in (SERVER_NAME, PADDING, TICKET, PRE_SHARED):
        return "present"
    if kind in (GROUPS, ALGORITHMS):
        return pairs(data[2:])
    if kind == VERSIONS:
        return pairs(data[1:])
    if kind == QUIC:
        return transport_parameters(data)
    if kind == ECH:
        size = struct.unpack(">H", data[6:8])[0]
        return f"suite {data[1:5].hex()}, key {size} bytes"
    if kind != KEY_SHARE:
        return data.hex()
    shares, at = [], 2
    while at < len(data):
        group, size = struct.unpack(">HH", data[at:at + 4])
        shares.append(f"{shown(group)} {size} bytes")
        at += 4 + size
    return shares


def client_hello(message: bytes) -> dict:
    """The fields of a handshake message `client_hello`."""
    at = 4 + 2 + 32
    session = message[at]
    at += 1 + session
    size = struct.unpack(">H", message[at:at + 2])[0]
    ciphers = pairs(message[at + 2:at + 2 + size])
    at += 2 + size
    compression = message[at + 1:at + 1 + message[at]].hex()
    at += 1 + message[at] + 2
    extensions: dict[str, object] = {}
    grease = []
    while at < len(message):
        kind, size = struct.unpack(">HH", message[at:at + 4])
        data, at = message[at + 4:at + 4 + size], at + 4 + size
        if kind in GREASE:
            grease.append(f"{size} bytes")
        elif kind != PADDING:   # it fills the hello up, whatever length the other fields have
            extensions[f"{kind}"] = extension(kind, data)
    return {"version": message[4:6].hex(), "session": f"{session} bytes", "ciphers": ciphers,
            "compression": compression, "grease": grease, "extensions": dict(sorted(extensions.items()))}


def expand(secret: bytes, label: bytes, size: int) -> bytes:
    label = b"tls13 " + label
    info = struct.pack(">HB", size, len(label)) + label + b"\0"
    return HKDFExpand(hashes.SHA256(), size, info).derive(secret)


@dataclass
class Datagram:
    """The first packet of a client's datagram: the header's open fields and the pieces of the hello inside."""

    fields: dict
    pieces: dict[int, bytes] = field(default_factory=dict)


def first_datagram(data: bytes) -> Datagram:
    """Opens an `Initial` packet: its keys come from the connection id in it."""
    version, at = data[1:5], 6 + data[5]
    wanted = data[6:at]
    source = data[at]
    at += 1 + source
    token, at = number(data, at)
    at += token
    size, at = number(data, at)
    salt, prefix = SALTS[version]
    extract = hmac.HMAC(salt, hashes.SHA256())
    extract.update(wanted)
    secret = expand(extract.finalize(), b"client in", 32)
    key, nonce, mask_key = (expand(secret, prefix + name, length)
                            for name, length in ((b"key", 16), (b"iv", 12), (b"hp", 16)))
    mask = Cipher(algorithms.AES(mask_key), modes.ECB()).encryptor().update(data[at + 4:at + 20])
    first = data[0] ^ (mask[0] & 0x0F)
    length = (first & 3) + 1
    count = bytes(a ^ b for a, b in zip(data[at:at + length], mask[1:]))
    nonce = bytes(a ^ b for a, b in zip(nonce, count.rjust(12, b"\0")))
    text = AESGCM(key).decrypt(nonce, data[at + length:at + size], bytes([first]) + data[1:at] + count)
    fields = {"version": version.hex(), "size": len(data), "wanted id": len(wanted), "own id": source,
              "token": token, "number": f"{length} bytes"}
    return Datagram(fields, crypto_frames(text))


def crypto_frames(text: bytes) -> dict[int, bytes]:
    """Offset → bytes of the hello, from the CRYPTO frames between padding and pings."""
    pieces, at = {}, 0
    while at < len(text):
        kind, at = number(text, at)
        if kind in (0, 1):
            continue
        if kind != 6:
            break
        offset, at = number(text, at)
        size, at = number(text, at)
        pieces[offset] = text[at:at + size]
        at += size
    return pieces


def joined(pieces: dict[int, bytes]) -> bytes | None:
    """The whole hello once every piece of it is there."""
    message = b""
    for offset in sorted(pieces):
        if offset > len(message):
            return None
        message = message[:offset] + pieces[offset]
    return message if len(message) > 4 and len(message) >= 4 + int.from_bytes(message[1:4], "big") else None
