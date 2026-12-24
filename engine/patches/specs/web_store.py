"""The anchored edits of `80-extensions/web-store.patch`: the Chrome Web Store installs into a profile again. The base
layer removes it to stay off Google; here every request of a profile leaves through its own gateway, so the store's
addresses, the store page's own API and Chrome's download and installation code are put back as they are in Chrome.
Looking for newer versions of what is installed is `extension_updates.py`."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/80-extensions/web-store.patch"

# How the base layer writes `google` and `.com` in the files it rewrites.
MASKED = "9oo91e"
MASKED_END = ".qjz9zk"


def restored(text: str) -> tuple[str, str]:
    """The edit that puts Google's own name back into `text` (written with {g} for `google` and {com} for `.com`)."""
    return text.format(g=MASKED, com=MASKED_END), text.format(g="google", com=".com")


DOWNLOAD_CRX = """void WebstoreInstaller::DownloadCrx(const ExtensionId& extension_id,
                                    InstallSource source) {
"""

START_CRX_INSTALLER = """void WebstoreInstaller::StartCrxInstaller(const DownloadItem& download) {
  DCHECK_CURRENTLY_ON(BrowserThread::UI);
  DCHECK(!crx_installer_.get());
"""

EDITS = {
    "extensions/common/extension_urls.cc": [
        restored('const char kChromeWebstoreBaseURL[] = "https://chrome.{g}{com}/webstore";\n'),
        restored('const char kNewChromeWebstoreBaseURL[] = "https://chromewebstore.{g}{com}/";\n'),
        restored('    "https://clients2.{g}{com}/service/update2/crx";\n'),
        restored('const char kChromeWebstoreApiURL[] = "https://chromewebstore.{g}apis{com}/";\n'),
    ],
    # `chrome.management` and `chrome.webstorePrivate` of the store's own page.
    "extensions/common/api/_api_features.json": [
        ('    "matches": [\n      "chrome://extensions/*",\n      "chrome://settings/*"\n    ]\n  }, {\n'
         '    "channel": "stable",\n    "contexts": ["web_page"],\n'
         f'    "matches": ["https://chromewebstore.{MASKED}{MASKED_END}/*"]\n',
         '    "matches": [\n      "chrome://extensions/*",\n      "chrome://settings/*"\n    ]\n  }, {\n'
         '    "channel": "stable",\n    "contexts": ["web_page"],\n'
         '    "matches": ["https://chromewebstore.google.com/*"]\n'),
        ('  "webstorePrivate": [{\n    "channel": "stable",\n    "contexts": ["web_page"],\n'
         f'    "matches": ["https://chromewebstore.{MASKED}{MASKED_END}/*"]\n',
         '  "webstorePrivate": [{\n    "channel": "stable",\n    "contexts": ["web_page"],\n'
         '    "matches": ["https://chromewebstore.google.com/*"]\n'),
    ],
    # Chrome's own bodies of the two functions that the base layer empties.
    "extensions/browser/webstore_installer.cc": [
        include_after("extensions/browser/webstore_installer.h", "luzarix/browser/hooks/update_request.h"),
        ("base::FilePath* g_download_directory_for_tests = nullptr;\n",
         "// Folder for downloading crx files from the webstore. This is used so that the\n"
         "// crx files don't go via the usual downloads folder.\n"
         "const base::FilePath::CharType kWebstoreDownloadFolder[] =\n"
         '    FILE_PATH_LITERAL("Webstore Downloads");\n'
         "\n"
         "base::FilePath* g_download_directory_for_tests = nullptr;\n"),
        (DOWNLOAD_CRX, DOWNLOAD_CRX + """  // Luzarix: the system the address names is the device model's.
  download_url_ = luzarix::hooks::WithModelSystem(
      browser_context_, GetWebstoreInstallURL(extension_id, source));
  MaybeAppendAuthUserParameter(approval_->authuser, download_url_);

  base::FilePath user_data_dir =
      ExtensionsBrowserClient::Get()->GetUserDataDir();
  base::FilePath download_path = user_data_dir.Append(kWebstoreDownloadFolder);

  base::FilePath download_directory(g_download_directory_for_tests
                                        ? *g_download_directory_for_tests
                                        : download_path);

  GetExtensionFileTaskRunner()->PostTaskAndReplyWithResult(
      FROM_HERE,
      base::BindOnce(&GetDownloadFilePath, download_directory, extension_id),
      base::BindOnce(&WebstoreInstaller::StartDownload, this, extension_id));
"""),
        (START_CRX_INSTALLER, START_CRX_INSTALLER + """
  const InstallApproval* approval = GetAssociatedApproval(download);
  DCHECK(approval);

  crx_installer_ =
      ExtensionsBrowserClient::Get()->CreateCrxInstallerFromDownloadItem(
          browser_context_, download);

  crx_installer_->set_expected_id(approval->extension_id);
  crx_installer_->set_is_gallery_install(true);
  crx_installer_->set_allow_silent_install(true);
  crx_installer_->AddInstallerCallback(base::BindOnce(
      &WebstoreInstaller::OnInstallerDone, weak_ptr_factory_.GetWeakPtr()));
  if (approval->withhold_permissions) {
    crx_installer_->set_withhold_permissions();
  }

  crx_installer_->InstallCrx(download.GetFullPath());
"""),
    ],
    "extensions/browser/BUILD.gn": [
        ('    "//google_apis/common:request_util",\n    "//net/traffic_annotation",\n'
         '    "//services/data_decoder/public/cpp",\n    "//ui/base",\n    "//url",\n  ]\n',
         '    "//google_apis/common:request_util",\n    "//luzarix/browser/hooks:update_request",\n'
         '    "//net/traffic_annotation",\n    "//services/data_decoder/public/cpp",\n    "//ui/base",\n    "//url",\n  ]\n'),
    ],
    # The store page has a process of its own, as in Chrome.
    "chrome/browser/extensions/chrome_content_browser_client_extensions_part.cc": [
        ("    GetOriginsRequiringDedicatedProcess() {\n"
         "  std::vector<url::Origin> list;\n",
         "    GetOriginsRequiringDedicatedProcess() {\n"
         "  std::vector<url::Origin> list;\n"
         "\n"
         "  // Require a dedicated process for the webstore origin.  See\n"
         "  // https://crbug.com/40094229.\n"
         "  list.push_back(url::Origin::Create(extension_urls::GetWebstoreLaunchURL()));\n"
         "  list.push_back(\n"
         "      url::Origin::Create(extension_urls::GetNewWebstoreLaunchURL()));\n"),
    ],
    # The store is asked for a package as Chrome asks.
    "components/update_client/update_query_params.cc": [
        ('constexpr char kCrx[] = "chromiumcrx";\n', 'constexpr char kCrx[] = "chromecrx";  // Luzarix: as in Chrome\n'),
    ],
}
