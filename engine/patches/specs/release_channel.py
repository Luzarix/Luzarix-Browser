"""The anchored edits of `20-fingerprint/identity/release-channel.patch`: the browser is a stable release, as the Chrome
it claims to be. A build without Google's branding has no channel, and Chromium takes that for a developer's: a page gets
push addresses of Google's test server, an extension sees every unfinished API. Asked in one place by all of Chrome."""

PATCH = "luzarix/20-fingerprint/identity/release-channel.patch"

EDITS = {
    "chrome/install_static/install_util.cc": [
        ("#endif\n\n  return version_info::Channel::UNKNOWN;\n",
         "#endif\n\n  // Luzarix: a stable release, as the Chrome it claims to be.\n"
         "  return version_info::Channel::STABLE;\n"),
    ],
}
