"""The Reporting API as in Google Chrome (WU-B3-10): a site that names an endpoint (`Reporting-Endpoints`) gets the
browser's reports — here a content security policy violation — within about a minute. A browser that never sends one is
recognised by that alone. The engine runs the way the service runs it, so the report leaves through the gateway.

The page is served over HTTPS (Chrome takes endpoints from secure origins only) with a certificate made for this run,
which the engine is told to accept by its key.

Usage: python engine/build/reporting_check.py --out <folder> [--exe <chrome.exe>] [--reference]
`--reference`: `--exe` is an ordinary Chrome (Chrome for Testing), the check of the check itself.
"""

from __future__ import annotations

import argparse
import base64
import datetime
import hashlib
import ipaddress
import json
import ssl
import subprocess
import sys
from pathlib import Path

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec

import common
from engine_session import Pages, end_processes
from lbc_host import Host, Route
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b306"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>reporting</title><img src="/blocked.png">"""
# Chrome sends what it gathered once a minute.
SECONDS = 90


def certificate(folder: Path) -> tuple[ssl.SSLContext, str]:
    """A TLS context with a fresh self-signed certificate of 127.0.0.1, and its key's hash as Chrome's switch wants it."""
    key = ec.generate_private_key(ec.SECP256R1())
    name = x509.Name([x509.NameAttribute(x509.NameOID.COMMON_NAME, "127.0.0.1")])
    now = datetime.datetime.now(datetime.timezone.utc)
    made = (x509.CertificateBuilder().subject_name(name).issuer_name(name).public_key(key.public_key())
            .serial_number(x509.random_serial_number()).not_valid_before(now - datetime.timedelta(days=1))
            .not_valid_after(now + datetime.timedelta(days=30))
            .add_extension(x509.SubjectAlternativeName([x509.IPAddress(ipaddress.ip_address("127.0.0.1"))]), False)
            .sign(key, hashes.SHA256()))
    file = folder / "server.pem"
    file.write_bytes(key.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8,
                                       serialization.NoEncryption()) + made.public_bytes(serialization.Encoding.PEM))
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(file)
    public = key.public_key().public_bytes(serialization.Encoding.DER, serialization.PublicFormat.SubjectPublicKeyInfo)
    return context, base64.b64encode(hashlib.sha256(public).digest()).decode()


def page_server(tls: ssl.SSLContext) -> Pages:
    headers: dict[str, dict[str, str]] = {"/": {}}
    pages = Pages({"/": PAGE}, headers, tls=tls)
    headers["/"].update({"Reporting-Endpoints": f'main="{pages.url("/reports")}"',
                         "Content-Security-Policy": "img-src 'none'; report-to main"})
    return pages


def violation(reports: list) -> dict | None:
    """The first content security policy report among the bodies the endpoint got."""
    found = [entry for body in reports if isinstance(body, list) for entry in body if entry.get("type") == "csp-violation"]
    return found[0] if found else None


def run_engine(exe: Path, work: Path, switch: str, pages: Pages) -> None:
    route = Route(300)
    host = Host(exe, work / "host", args=["--luzarix-window=offscreen", switch], route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), work / "user-data", [pages.url("/")],
                  restore_session=False)
        pages.wait(1, SECONDS)
    finally:
        host.stop()
        route.close()


def run_reference(exe: Path, work: Path, switch: str, pages: Pages) -> None:
    subprocess.Popen([str(exe), f"--user-data-dir={work}", "--no-first-run", "--no-default-browser-check",
                      "--disable-field-trial-config", switch, pages.url("/")],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        pages.wait(1, SECONDS)
    finally:
        end_processes(work.name)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--reference", action="store_true", help="--exe is an ordinary Chrome")
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    work = work_folder("lb-reporting-")
    tls, key_hash = certificate(work)
    pages = page_server(tls)
    try:
        (run_reference if args.reference else run_engine)(
            args.exe, work, f"--ignore-certificate-errors-spki-list={key_hash}", pages)
    finally:
        pages.close()
    report = violation(pages.reports)
    checks = {"the page was loaded": any(r["path"] == "/" for r in pages.requests),
              "the violation was reported": bool(report)
              and report["body"].get("effectiveDirective") == "img-src"}
    (args.out / "reporting.json").write_text(json.dumps({"checks": checks, "reports": pages.reports}, indent=1),
                                             encoding="utf-8")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
