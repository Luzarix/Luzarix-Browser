"""The anchored edits of `20-fingerprint/identity/chrome-release.patch`: the browser is a stable release of Google
Chrome where a page can tell. A build without Google's branding has no release channel, which Chromium takes for a
developer's: a push subscription has an address of Google's test server, an extension sees every unfinished API. And it
keeps pages away from `chromium:` addresses, where Chrome refuses `google-chrome:` ones: one `window.open()` tells."""

PATCH = "luzarix/20-fingerprint/identity/chrome-release.patch"

EDITS = {
    # All of Chrome asks here.
    "chrome/install_static/install_util.cc": [
        ("#endif\n\n  return version_info::Channel::UNKNOWN;\n",
         "#endif\n\n  // Luzarix: a stable release, as the Chrome it claims to be.\n"
         "  return version_info::Channel::STABLE;\n"),
    ],
    # The picture of the browser's own pages; without Google's branding it holds a release for a test and ends the browser.
    "chrome/browser/ui/webui/current_channel_logo.cc": [
        ("    case version_info::Channel::STABLE:\n      CHECK_IS_TEST();\n      [[fallthrough]];\n#endif\n",
         "    // Luzarix: this build is a stable release.\n    case version_info::Channel::STABLE:\n#endif\n"),
    ],
    # The addresses Windows starts Chrome with: refused to a page here, unwrapped by the browser there. The installer
    # keeps its own name, so the scheme of a Chrome on this computer stays with it.
    "chrome/renderer/chrome_content_renderer_client.cc": [
        ('#else\n    WebSecurityPolicy::RegisterURLSchemeAsDirectLaunch(\n        WebString::FromAscii("chromium"));\n',
         '#else\n    // Luzarix: Google Chrome\'s.\n    WebSecurityPolicy::RegisterURLSchemeAsDirectLaunch(\n'
         '        WebString::FromAscii("google-chrome"));\n'),
    ],
    "chrome/browser/shell_integration_win.cc": [
        ("  return install_static::GetDirectLaunchUrlScheme();\n",
         "  // Luzarix: Google Chrome's, as in the renderer.\n  return \"google-chrome\";\n"),
    ],
}
