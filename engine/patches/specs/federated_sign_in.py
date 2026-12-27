"""The anchored edit of `20-fingerprint/identity/federated-sign-in.patch`: "Sign in with Google" and other services
through the browser (FedCM), which ungoogled-chromium switches off. The interface stood in the page all the same and
refused every site, and the service of the sign-in was never asked, which it can tell."""

PATCH = "luzarix/20-fingerprint/identity/federated-sign-in.patch"

EDITS = {
    "content/public/common/content_features.cc": [
        ("BASE_FEATURE(kFedCm, base::FEATURE_DISABLED_BY_DEFAULT);\n",
         "// Luzarix: on, as in Chrome.\n"
         "BASE_FEATURE(kFedCm, base::FEATURE_ENABLED_BY_DEFAULT);\n"),
    ],
}
