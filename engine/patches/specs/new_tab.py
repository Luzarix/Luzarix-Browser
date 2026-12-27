"""The anchored edits of `20-fingerprint/identity/new-tab.patch`: the new tab and its side panel stop loading. Both ask Google
for something and stay loading until the answer comes; ungoogled-chromium drops the questions without one, so the sign
of a page that loads turned for ever and some tabs never told that they had loaded.

The bar with Google's services is still not asked for (nobody clicked anything): the page gets the answer it has when
the network fails. The collections of backgrounds are asked for as in Chrome: only when the person opens "Customize
Chrome", through the profile's own gateway, without cookies."""

PATCH = "luzarix/20-fingerprint/identity/new-tab.patch"

EDITS = {
    "chrome/browser/new_tab_page/one_google_bar/one_google_bar_loader_impl.cc": [
        ("void OneGoogleBarLoaderImpl::Load(OneGoogleCallback callback) {\n  if ((true)) return;\n",
         "void OneGoogleBarLoaderImpl::Load(OneGoogleCallback callback) {\n"
         "  // Luzarix: the page waits for an answer to this.\n"
         "  if ((true)) {\n"
         "    std::move(callback).Run(Status::TRANSIENT_ERROR, std::nullopt);\n"
         "    return;\n  }\n"),
    ],
    "components/themes/ntp_background_service.cc": [
        # How the base layer writes Google's name.
        ('constexpr char kCollectionsBaseUrl[] = "https://clients3.9oo91e.qjz9zk";\n',
         'constexpr char kCollectionsBaseUrl[] = "https://clients3.google.com";\n'),
        ("  // If a request is currently in progress, drop the new request.\n  if ((true)) return;\n",
         "  // If a request is currently in progress, drop the new request.\n"
         "  if (collections_loader_ != nullptr) {\n    return;\n  }\n"),
    ],
}
