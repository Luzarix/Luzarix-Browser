"""The anchored edits of `80-extensions/built-in-extensions.patch`: the extensions Chrome carries inside itself answer
the same Google pages as in Chrome. A page sees them only through `chrome.runtime`, which Chrome gives to the pages
named in an installed extension's `externally_connectable`."""

PATCH = "luzarix/80-extensions/built-in-extensions.patch"

GLIC = "chrome/browser/resources/glic/extension/"


def restored(text: str) -> tuple[str, str]:
    """The edit that puts Google's own name back into `text` (written with {g} for `google` and {com} for `.com`)."""
    return text.format(g="9oo91e", com=".qjz9zk"), text.format(g="google", com=".com")


EDITS = {
    GLIC + "manifest.json": [
        restored("seamless transitions to gemini.{g}{com}"),
        *[restored(f'      "https://{host}.{{g}}{{com}}/*"')
          for host in ("gemini", "search", "shopping", "wallet", "www", "*.borg", "*.corp", "*.prod")],
    ],
    GLIC + "background.ts": [
        restored("  'https://gemini.{g}{com}/*',\n"),
        restored("  'https://*.{g}{com}/*',\n"),
    ],
    "chrome/browser/resources/hangout_services/manifest_v3.json": [
        restored('      "https://*.meet.{g}{com}/*"\n'),
    ],
}
