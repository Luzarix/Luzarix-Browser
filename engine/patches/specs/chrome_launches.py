"""The anchored edits of `identity/chrome-launches.patch`: before Chrome builds its feature list, the features Google
launched through field trials to every Chrome of this version that pages can see join the command line's feature
switches (ungoogled-chromium applies no field-trial seed; `engine/build/chrome_launches.py` writes the list)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/identity/chrome-launches.patch"

# variations::CreateFeatureList() asks for the manager once, between turning about:flags into switches and building the
# feature list.
FLAGS_APPLIED = ("ChromeFeatureListCreator::GetOrCreateMetricsServicesManager() {\n"
                 "  // `variations::CreateFeatureList()` calls this once, before\n"
                 "  // `TakeMetricsServicesManager()`.\n"
                 "  CHECK(!metrics_services_manager_);\n")
DEPS_ANCHOR = '    "//chrome/browser/resource_coordinator:utils",\n'

EDITS = {
    "chrome/browser/metrics/chrome_feature_list_creator.cc": [
        include_after("chrome/browser/metrics/chrome_feature_list_creator.h",
                      "luzarix/browser/hooks/chrome_launches.h"),
        (FLAGS_APPLIED,
         FLAGS_APPLIED +
         "\n  // Luzarix: Chrome's field-trial launches that pages can see, as the\n"
         "  // seed of a Google Chrome of this version switches them.\n"
         "  luzarix::hooks::AddChromeLaunches(*base::CommandLine::ForCurrentProcess());\n"),
    ],
    "chrome/browser/metrics/BUILD.gn": [
        (DEPS_ANCHOR, DEPS_ANCHOR + '    "//luzarix/browser/hooks:chrome_launches",\n'),
    ],
}
