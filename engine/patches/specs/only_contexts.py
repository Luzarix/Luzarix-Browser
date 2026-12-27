"""The anchored edits of `10-profile/only-contexts.patch`: in a host the service controls every window belongs to a
context. The host's own start profile, a guest and a profile made in the browser have no device model, so a site in a
window of theirs would see the real computer; and the profiles are chosen in the manager, not in Chrome's picker."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/10-profile/only-contexts.patch"
HEADER = "luzarix/browser/profile/profile_context_options.h"

EDITS = {
    # Every way to a window asks here.
    "chrome/browser/ui/browser_window/internal/create_browser_window_non_android.cc": [
        include_after("chrome/browser/ui/browser_window/public/create_browser_window.h", HEADER),
        ("  if (!IncognitoModePrefs::CanOpenBrowser(&profile) ||\n",
         "  // Luzarix: a profile without a device model has no windows.\n"
         "  if (!luzarix::profile::IsInUse(profile.GetPath()) ||\n"
         "      !IncognitoModePrefs::CanOpenBrowser(&profile) ||\n"),
    ],
    "chrome/browser/ui/browser_window/internal/BUILD.gn": [
        ('      "//chrome/browser/ttc/core",\n', '      "//chrome/browser/ttc/core",\n      "//luzarix/browser/profile",\n'),
    ],
    "chrome/browser/ui/views/profiles/BUILD.gn": [
        ('    deps = [\n      ":first_run_flow_controller",\n      ":profile_management_flow_controller",\n'
         '      ":profile_management_flow_controller_impl",\n      ":profile_picker_feature_promo_controller",\n',
         '    deps = [\n      "//luzarix/browser/profile",\n      ":first_run_flow_controller",\n'
         '      ":profile_management_flow_controller",\n      ":profile_management_flow_controller_impl",\n'
         '      ":profile_picker_feature_promo_controller",\n'),
    ],
    "chrome/browser/ui/views/profiles/profile_picker_view.cc": [
        include_after("google_apis/gaia/gaia_id.h", HEADER),
        ("void ProfilePicker::Show(Params&& params) {\n",
         "void ProfilePicker::Show(Params&& params) {\n"
         "  // Luzarix: the manager is where a profile is picked.\n"
         "  if (luzarix::profile::ServesContextsOnly()) {\n"
         "    return;\n"
         "  }\n"),
    ],
}
