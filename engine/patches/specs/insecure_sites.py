"""The anchored edits of `40-window/insecure-sites.patch`: the dialog in which Chrome asks before it loads a site
without HTTPS, over a page that stays blank meanwhile, is reported to the control endpoint (lbc/1 `dialog.opened`,
kind `insecure_site`); the API answers it with `dialogs.answer`. In an offscreen window nobody could see or press it."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/40-window/insecure-sites.patch"

EDITS = {
    "chrome/browser/ssl/ask_before_http_dialog_controller.cc": [
        include_after("chrome/browser/ssl/ask_before_http_dialog_controller.h",
                      "luzarix/browser/hooks/dialog_events.h"),
        ("  views::View* focused_view = model_host->GetInitiallyFocusedView();\n  CHECK(focused_view);\n"
         "  focused_view->RequestFocus();\n",
         "  views::View* focused_view = model_host->GetInitiallyFocusedView();\n  CHECK(focused_view);\n"
         "  focused_view->RequestFocus();\n"
         "  // Luzarix: lbc/1 `dialog.opened` (answered over the API).\n"
         "  luzarix::hooks::NotifyInsecureSite(\n"
         "      web_contents, l10n_util::GetStringUTF16(IDS_ABH_PROMPT_TITLE),\n"
         "      url::Origin::Create(request_url).Serialize());\n"),
        ("#include \"ui/events/event.h\"\n", "#include \"ui/events/event.h\"\n#include \"url/origin.h\"\n"),
    ],
    "chrome/browser/ssl/BUILD.gn": [
        ('    "//components/safe_browsing/core/browser:safe_browsing_metrics_collector",\n  ]\n\n'
         '  if (enable_captive_portal_detection) {\n',
         '    "//components/safe_browsing/core/browser:safe_browsing_metrics_collector",\n'
         '    "//luzarix/browser/hooks:dialogs",\n  ]\n\n'
         '  if (enable_captive_portal_detection) {\n'),
    ],
}
