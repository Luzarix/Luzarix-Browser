"""The anchored edits of `20-fingerprint/identity/installed-apps.patch`: Google Chrome comes with web apps of Google's own
(Gmail, Docs, Drive, Sheets, Slides, YouTube), and the site of an installed app gets lasting storage when it asks for it
(`navigator.storage.persist()`). Chromium installs none of them and refused. The two domains count as installed here; no
app and no shortcut appears."""

PATCH = "luzarix/20-fingerprint/identity/installed-apps.patch"

EDITS = {
    "chrome/browser/storage/persistent_storage_permission_context.cc": [
        ("  if (installed_registerable_domains.contains(registerable_domain)) {\n",
         "  // Luzarix: the web apps every Google Chrome comes with.\n"
         '  installed_registerable_domains.insert("google.com");\n'
         '  installed_registerable_domains.insert("youtube.com");\n'
         "  if (installed_registerable_domains.contains(registerable_domain)) {\n"),
    ],
}
