"""The anchored edits of `40-window/login-dialogs.patch`: the dialog Chrome shows when a server asks for a name and a
password is reported to the control endpoint (lbc/1 `dialog.opened`, kind `login`); the API answers it with
`dialogs.answer`."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/40-window/login-dialogs.patch"

EDITS = {
    "chrome/browser/ui/login/login_handler.cc": [
        include_after("extensions/buildflags/buildflags.h", "luzarix/browser/hooks/dialog_events.h"),
        ("  if (success) {\n    NotifyAuthNeeded();\n",
         "  if (success) {\n    NotifyAuthNeeded();\n"
         "    // Luzarix: lbc/1 `dialog.opened` (answered over the API).\n"
         "    luzarix::hooks::NotifyLoginDialog(web_contents(), authority, explanation,\n"
         "                                      auth_info().challenger.Serialize());\n"),
    ],
    "chrome/browser/ui/login/BUILD.gn": [
        ('    "//extensions/buildflags",\n    "//services/network/public/cpp",\n',
         '    "//extensions/buildflags",\n    "//luzarix/browser/hooks:dialogs",\n'
         '    "//services/network/public/cpp",\n'),
    ],
}
