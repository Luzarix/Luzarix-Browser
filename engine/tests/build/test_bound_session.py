"""`bound_session.py`: who proves the same key stays signed in, who brings another does not."""

import base64
import json

from bound_session import BoundSession
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.utils import decode_dss_signature
from cryptography.hazmat.primitives.hashes import SHA256


def pack(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).decode().rstrip("=")


def proof(private: ec.EllipticCurvePrivateKey, challenge: str) -> dict[str, str]:
    numbers = private.public_key().public_numbers()
    key = {"kty": "EC", "crv": "P-256", **{name: pack(getattr(numbers, name).to_bytes(32, "big")) for name in "xy"}}
    head = pack(json.dumps({"alg": "ES256", "typ": "dbsc+jwt", "jwk": key}).encode())
    signed = f"{head}.{pack(json.dumps({'jti': challenge}).encode())}"
    r, s = decode_dss_signature(private.sign(signed.encode(), ec.ECDSA(SHA256())))
    return {"Secure-Session-Response": f"{signed}.{pack(r.to_bytes(32, 'big') + s.to_bytes(32, 'big'))}"}


def test_a_session_stays_with_its_key():
    site, key = BoundSession(), ec.generate_private_key(ec.SECP256R1())
    assert f'challenge="{site.ask()}"'.count('"') == 2 and "/bound/start" in site.registration()["Secure-Session-Registration"]
    status, headers, body = site.answer(proof(key, site.challenge))
    assert status == 200 and site.cookies[-1] in headers["Set-Cookie"] and json.loads(body)["session_identifier"] == "account"
    status, headers, _ = site.answer({})
    assert status == 403 and site.challenge in headers["Secure-Session-Challenge"]
    assert site.answer(proof(key, site.challenge))[0] == 200 and len(site.cookies) == 2 and not site.refused
    assert site.answer(proof(ec.generate_private_key(ec.SECP256R1()), site.challenge))[0] == 403
    assert site.answer(proof(key, "an old challenge"))[0] == 403
    assert site.refused == ["another key", "another challenge"]
