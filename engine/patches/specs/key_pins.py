"""The anchored edits of `30-network/key-pins.patch`: Chrome refuses a certificate chain without the keys Google built
in for the site (Google's own sites, `pinning-test.badssl.com`, others of the list). Chromium leaves that to builds
with Google's branding, so any page could tell this browser from Chrome by one picture of a pinned site that loads. The
list a build carries is good for ten weeks; the service keeps the newer ones of Chrome's component for the engine."""

PATCH = "luzarix/30-network/key-pins.patch"

EDITS = {
    "net/cert/key_pinning_state_chrome.cc": [
        ("// Static pinning is only enabled for official builds to make sure that\n"
         "// others don't end up with pins that cannot be easily updated. The code is\n"
         "// still compiled otherwise so that tests can be run without requiring to do an\n"
         "// official build.\n"
         "#if !BUILDFLAG(GOOGLE_CHROME_BRANDING)\n    false;\n#else\n    true;\n#endif\n",
         "    // Luzarix: on, as in Chrome: a page sees whether a pinned site loads.\n"
         "    true;\n"),
    ],
}
