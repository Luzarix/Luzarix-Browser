# 80-extensions

Extensions as in Chrome: the store installs into a profile, an installed extension sees what it sees in Chrome, and
the extensions Chrome carries inside itself answer the same pages. Installing, switching and removing by the service
needs no hook: `//luzarix/browser/profile_extensions` calls Chrome's own installer and registrar (`docs/control.md`).

| Patch | Hook | What it does |
|---|---|---|
| `web-store.patch` | `extension_urls.cc`, `_api_features.json`, `WebstoreInstaller::DownloadCrx()` / `StartCrxInstaller()`, the origins with a process of their own, the product name in the package request | puts back what the base layer removes: the store's addresses, `chrome.webstorePrivate` and `chrome.management` of the store page, Chrome's own download and installation code. Requests leave through the profile's gateway like every other; the system in the address of a package is the model's. Written from `engine/patches/specs/web_store.py` |
| `built-in-extensions.patch` | the manifests of the component extensions "Gemini in Chrome" and "Google Hangouts" | their `externally_connectable` pages: `chrome.runtime` exists on `www.google.com` and `meet.google.com` as in Chrome. The second one also needs `enable_hangout_services_extension` (`engine/build/gn_args`). Written from `engine/patches/specs/built_in_extensions.py` |
| `extension-apis.patch` | `ChromeExtensionsBrowserClient` (release channel); `chrome.system.cpu.getInfo()`, `chrome.system.memory.getInfo()` | the APIs of Chrome's stable channel instead of every unfinished one; `luzarix::hooks::ApplyModelProcessors()` / `ApplyModelMemory()`: processors and memory of the profile's model (row 3). Written from `engine/patches/specs/extension_apis.py` |
| `extension-updates.patch` | `UpdateCheckerImpl::CheckForUpdates()`, `ChromeUpdateClientConfig` (address, cookies, `GetProtocolHandlerFactory()`), `ExtensionUpdater::EraseUnupdatableIds()` | Chrome's own updater works again for the extensions that came from the store: at the start of a profile and about every five hours, each profile for itself and through its own gateway. The client of Chrome's components stays silent. `luzarix::hooks::WithModelSystem()`: the request names the computer of the model (`update_request.h`). Written from `engine/patches/specs/extension_updates.py` |

## Updates of extensions

- Asked about are the extensions with the store's mark: installed from the store's page, or from a `.crx` with the
  store's signature through the API. Chrome takes a missing update address for the store's; without the condition of
  the patch the ids of a user's own folders and archives would go to Google.
- The request holds what Chrome's holds (`components/update_client/protocol_serializer_json.cc`): ids, versions and
  states of the extensions, the counters Chrome keeps per profile, the system, the memory. System, memory and
  processor are the model's; the monthly update of Windows (the last number of the version) is this computer's, for a
  model names none; "managed by a company" is never said.
- Without a network a check ends without an answer and the next one is due in about five hours. Nothing is shown.
- Chrome replaces the extension in the profile's own folder. A newer version that asks for more permissions is
  switched off until the user agrees, in the window or by switching it on through the API. Both reach the service as
  `extensions.changed`.
- `engine/build/extension_updates_check.py` answers the engine from a server of its own and checks the question. It
  cannot give a newer version: Chrome takes one only with the store's signature. By hand, once per Chromium version:
  install an old `.crx` of an extension from the store through the API, start the profile again and see the new
  version in `extensions.list`.

## Left as the base layer has it

| What | Effect |
|---|---|
| Updates from an extension's own server (`update_url` in the manifest) | off: such an extension stays at its version until a newer package is installed |
| The store's word that an extension is malicious or was taken down | not acted on: the base layer has no Safe Browsing. Chrome would switch the extension off |
| Verification of an extension's files against the store's signed list | off: Chrome would repair a changed file |
| `chrome.system.cpu.getInfo().modelName` and the times of the processors | the computer's own: a device model names no processor |
| The store's question before an installation | a dialog of the system window. A profile without a window has nobody to answer it: `extensions.install` is the way there |
| `chrome.privacy.services.safeBrowsingEnabled` and `safeBrowsingExtendedReportingEnabled` | absent: the base layer has no Safe Browsing. Only an extension with the `privacy` permission sees it |
| Other values of `chrome.privacy` | an extension with that permission reads the profile's own settings: saving of passwords, autofill, translation, search suggestions and the pages for unreachable sites are off by default |
