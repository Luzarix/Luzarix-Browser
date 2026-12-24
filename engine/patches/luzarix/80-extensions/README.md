# 80-extensions

Extensions as in Chrome: the store installs into a profile, an installed extension sees what it sees in Chrome, and
the extensions Chrome carries inside itself answer the same pages. Installing, switching and removing by the service
needs no hook: `//luzarix/browser/profile_extensions` calls Chrome's own installer and registrar (`docs/control.md`).

| Patch | Hook | What it does |
|---|---|---|
| `web-store.patch` | `extension_urls.cc`, `_api_features.json`, `WebstoreInstaller::DownloadCrx()` / `StartCrxInstaller()`, the origins with a process of their own, the product name in the package request | puts back what the base layer removes: the store's addresses, `chrome.webstorePrivate` and `chrome.management` of the store page, Chrome's own download and installation code. Requests leave through the profile's gateway like every other. Written from `engine/patches/specs/web_store.py` |
| `built-in-extensions.patch` | the manifests of the component extensions "Gemini in Chrome" and "Google Hangouts" | their `externally_connectable` pages: `chrome.runtime` exists on `www.google.com` and `meet.google.com` as in Chrome. The second one also needs `enable_hangout_services_extension` (`engine/build/gn_args`). Written from `engine/patches/specs/built_in_extensions.py` |
| `extension-apis.patch` | `ChromeExtensionsBrowserClient` (release channel); `chrome.system.cpu.getInfo()`, `chrome.system.memory.getInfo()` | the APIs of Chrome's stable channel instead of every unfinished one; `luzarix::hooks::ApplyModelProcessors()` / `ApplyModelMemory()`: processors and memory of the profile's model (row 3). Written from `engine/patches/specs/extension_apis.py` |

## Left as the base layer has it

| What | Effect |
|---|---|
| Looking for new versions of installed extensions | off: an extension stays at its version until it is installed again, from the store or through the API |
| Verification of an extension's files against the store's signed list | off: Chrome would repair a changed file |
| `chrome.system.cpu.getInfo().modelName` and the times of the processors | the computer's own: a device model names no processor |
| The store's question before an installation | a dialog of the system window. A profile without a window has nobody to answer it: `extensions.install` is the way there |
| `chrome.privacy.services.safeBrowsingEnabled` and `safeBrowsingExtendedReportingEnabled` | absent: the base layer has no Safe Browsing. Only an extension with the `privacy` permission sees it |
| Other values of `chrome.privacy` | an extension with that permission reads the profile's own settings: saving of passwords, autofill, translation, search suggestions and the pages for unreachable sites are off by default |
