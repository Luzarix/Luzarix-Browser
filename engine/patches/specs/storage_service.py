"""The anchored edits of `10-profile/storage-service.patch`: in a host the service controls the storage service (local
and session storage) runs in the browser process, because a sandboxed one reaches only the host's own user data folder
and a context's profile folder lies outside it."""

PATCH = "luzarix/10-profile/storage-service.patch"

EDITS = {
    "chrome/browser/chrome_content_browser_client.cc": [
        ("ChromeContentBrowserClient::GetSandboxedStorageServiceDataDirectory() {\n",
         "ChromeContentBrowserClient::GetSandboxedStorageServiceDataDirectory() {\n"
         "  // Luzarix: profile folders of lbc/1 contexts lie outside the user data\n"
         "  // folder; the storage service then runs in the browser process.\n"
         "  if (luzarix::StorageServiceInBrowserProcess()) {\n"
         "    return base::FilePath();\n"
         "  }\n"),
    ],
}
