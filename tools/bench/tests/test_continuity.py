"""The site of the transfer check knows the one who signed in, and nobody else."""

from __future__ import annotations

import json
import re
import urllib.request

import sign_in


def account(site: sign_in.SignIn, headers: dict[str, str]) -> dict:
    with urllib.request.urlopen(urllib.request.Request(site.url("/account"), headers=headers)) as page:
        return json.loads(re.search("<pre>(.*)</pre>", page.read().decode())[1])


def test_the_site_knows_who_signed_in():
    with sign_in.SignIn() as site:
        with urllib.request.urlopen(site.url("/sign-in")) as page:
            lasting, session = (cookie.split(";")[0] for cookie in page.headers.get_all("Set-Cookie"))
            hints = page.headers["Accept-CH"].split(", ")
        assert account(site, {"Cookie": f"{lasting}; {session}", hints[0]: "19"}) == {
            "lasting": True, "session": True, "hints": hints[:1]}
        assert account(site, {"Cookie": f"{lasting}; session=other"}) == {"lasting": True, "session": False, "hints": []}
