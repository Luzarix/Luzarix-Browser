"""A site's side of a session bound to a key of the browser (Device Bound Session Credentials, DBSC): the sign-in asks
for a key, a cookie of a few seconds is given for every proof signed by it, and nobody else's proof is taken. Chrome
binds a session only over HTTPS without certificate errors."""

from __future__ import annotations

import base64
import json
import secrets
from collections.abc import Mapping

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.utils import encode_dss_signature
from cryptography.hazmat.primitives.hashes import SHA256

SECONDS = 3
START, RENEW = "/bound/start", "/bound/renew"
RULE = "Path=/; Secure; HttpOnly; SameSite=Lax"
SESSION = {"session_identifier": "account", "refresh_url": RENEW, "scope": {"include_site": False},
           "credentials": [{"type": "cookie", "name": "bound", "attributes": RULE}]}


def unpack(part: str) -> bytes:
    return base64.urlsafe_b64decode(part + "=" * (-len(part) % 4))


def read_proof(token: str) -> tuple[dict | None, dict]:
    """The key a proof carries (a registration's) and what it says; the signature is not checked yet."""
    header, claims = (json.loads(unpack(part)) for part in token.split(".")[:2])
    return header.get("jwk") or claims.get("key"), claims


def signed_by(token: str, key: dict) -> bool:
    """The proof is signed (ES256) by the private half of `key`."""
    signed, _, signature = token.rpartition(".")
    x, y = (int.from_bytes(unpack(key[name]), "big") for name in "xy")
    raw = unpack(signature)
    pair = encode_dss_signature(int.from_bytes(raw[:32], "big"), int.from_bytes(raw[32:], "big"))
    try:
        ec.EllipticCurvePublicNumbers(x, y, ec.SECP256R1()).public_key().verify(pair, signed.encode(), ec.ECDSA(SHA256()))
    except InvalidSignature:
        return False
    return True


class BoundSession:
    """`cookies`: every value given, the newest last; `refused`: why a proof was not taken. The first proof brings the
    key, every later one must be signed by the same."""

    def __init__(self):
        self.key: dict | None = None
        self.challenge = ""
        self.cookies: list[str] = []
        self.refused: list[str] = []

    def ask(self) -> str:
        self.challenge = secrets.token_hex(16)
        return self.challenge

    def registration(self) -> dict[str, str]:
        """The header of the page one signs in on."""
        return {"Secure-Session-Registration": f'(ES256);path="{START}";challenge="{self.ask()}"'}

    def takes(self, token: str) -> bool:
        key, claims = read_proof(token)
        if claims.get("jti") != self.challenge:
            self.refused.append("another challenge")
        elif not signed_by(token, self.key or key or {"x": "", "y": ""}):
            self.refused.append("another key")
        else:
            self.key = self.key or key
            return True
        return False

    def answer(self, headers: Mapping[str, str]) -> tuple[int, dict[str, str], bytes]:
        """To a request of the browser at `START` or `RENEW` (`engine_session.Pages.answers`)."""
        token = (headers.get("Secure-Session-Response") or "").strip('"')
        if not token or not self.takes(token):
            return 403, {"Secure-Session-Challenge": f'"{self.ask()}";id="account"'}, b""
        self.cookies.append(secrets.token_hex(16))
        cookie = f"bound={self.cookies[-1]}; Max-Age={SECONDS}; {RULE}"
        return 200, {"Content-Type": "application/json", "Set-Cookie": cookie}, json.dumps(SESSION).encode()
