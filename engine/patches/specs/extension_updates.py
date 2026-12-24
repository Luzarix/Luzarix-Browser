"""The anchored edits of `80-extensions/extension-updates.patch`: Chrome's own updater keeps the extensions of a profile
that came from the Chrome Web Store at their newest version, as in Chrome. The base layer ends every check of Chrome's
update client before it asks and masks the address; here the extensions' client asks again, through the profile's own
gateway, while the client of Chrome's components stays silent."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/80-extensions/extension-updates.patch"

UPDATER = "chrome/browser/extensions/updater/"
CONFIG = UPDATER + "chrome_update_client_config.cc"


def restored(text: str) -> tuple[str, str]:
    """The edit that puts Google's own name back into `text` (written with {g} for `google` and {com} for `.com`)."""
    return text.format(g="9oo91e", com=".qjz9zk"), text.format(g="google", com=".com")


def own_address(function: str) -> tuple[str, str]:
    """The edit that gives the extensions' client Chrome's address itself."""
    return f"  return impl_.{function}();\n", "  return {GURL(kExtensionUpdateUrl)};\n"


EDITS = {
    "components/update_client/update_checker.cc": [
        ('#include "components/update_client/update_engine.h"\n',
         '#include "components/update_client/update_engine.h"\n'
         '#include "components/update_client/update_query_params.h"  // Luzarix\n'),
        ("    UpdateCheckCallback update_check_callback) {\n  return;\n",
         "    UpdateCheckCallback update_check_callback) {\n"
         "  // Luzarix: only the extensions of a profile are asked about. Chrome's own\n"
         "  // components stay silent, as the base layer leaves them.\n"
         "  if (config_->GetProdId() !=\n"
         "      UpdateQueryParams::GetProdIdString(UpdateQueryParams::CRX)) {\n"
         "    return;\n"
         "  }\n"),
    ],
    CONFIG: [
        include_after(UPDATER + "chrome_update_client_config.h", "luzarix/browser/hooks/update_request.h"),
        ("using FactoryCallback = ChromeUpdateClientConfig::FactoryCallback;\n",
         "using FactoryCallback = ChromeUpdateClientConfig::FactoryCallback;\n"
         "\n"
         "// Luzarix: Chrome's address. The client of Chrome's components, whose settings\n"
         "// this one takes, keeps the base layer's.\n"
         "constexpr char kExtensionUpdateUrl[] =\n"
         '    "https://update.googleapis.com/service/update2/json";\n'),
        own_address("UpdateUrl"),
        own_address("PingUrl"),
        restored("                // from chrome.{g}{com}, so send cookies if and only if that\n"),
        restored('                  return url.DomainIs("chrome.{g}{com}");\n'),
        ("  return impl_.GetProtocolHandlerFactory();\n",
         "  // Luzarix: the computer the requests name is the device model's.\n"
         "  return luzarix::hooks::WithModelSystem(context_.get(),\n"
         "                                         impl_.GetProtocolHandlerFactory());\n"),
    ],
    UPDATER + "authenticated_network_fetcher.cc": [
        restored('  if (!url.DomainIs("{g}{com}")) {{\n'),
    ],
    # A folder or a .zip file that the API installed sits where the store's extensions do.
    UPDATER + "extension_updater.cc": [
        ("      if (!Manifest::IsAutoUpdateableLocation(extension->location())) {\n        return true;\n      }\n",
         "      if (!Manifest::IsAutoUpdateableLocation(extension->location())) {\n        return true;\n      }\n"
         "      // Luzarix: only what came from the store is asked about. Chrome takes a\n"
         "      // missing update address for the store's, and the service installs\n"
         "      // folders and archives of the user in the location of store extensions.\n"
         "      if (!extension->from_webstore()) {\n        return true;\n      }\n"),
    ],
    "chrome/browser/extensions/BUILD.gn": [
        ('    "//components/update_client:common_impl",\n',
         '    "//components/update_client:common_impl",\n    "//luzarix/browser/hooks:update_request",\n'),
    ],
}
