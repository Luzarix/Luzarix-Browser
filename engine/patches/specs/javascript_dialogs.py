"""The anchored edits of `40-window/javascript-dialogs.patch`: a page's JavaScript dialog is reported to the control
endpoint (lbc/1 `dialog.opened`) when Chrome's tab-modal dialog manager shows it or holds it for a background tab,
and when a beforeunload dialog is asked for; the API answers it with `dialogs.answer`."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/40-window/javascript-dialogs.patch"

EDITS = {
    "components/javascript_dialogs/tab_modal_dialog_manager.cc": [
        include_after("components/javascript_dialogs/tab_modal_dialog_manager.h",
                      "luzarix/browser/hooks/dialog_events.h"),
        ("  delegate_->WillRunDialog();\n",
         "  // Luzarix: lbc/1 `dialog.opened` (answered over the API).\n"
         "  luzarix::hooks::NotifyDialogOpened(alerting_web_contents,\n"
         "                                     static_cast<int>(dialog_type),\n"
         "                                     truncated_message_text,\n"
         "                                     truncated_default_prompt_text);\n"
         "  delegate_->WillRunDialog();\n"),
        ("  return GetAppModalDialogManager()->RunBeforeUnloadDialogWithOptions(\n",
         "  // Luzarix: lbc/1 `dialog.opened` for a beforeunload dialog.\n"
         "  luzarix::hooks::NotifyBeforeUnloadDialog(web_contents);\n"
         "  return GetAppModalDialogManager()->RunBeforeUnloadDialogWithOptions(\n"),
    ],
    "components/javascript_dialogs/BUILD.gn": [
        ('    "//components/javascript_dialogs/core:util",\n',
         '    "//components/javascript_dialogs/core:util",\n    "//luzarix/browser/hooks:dialogs",\n'),
    ],
    "components/javascript_dialogs/DEPS": [
        ('  "+content/public/common",\n',
         '  "+content/public/common",\n  "+luzarix/browser/hooks/dialog_events.h",\n'),
    ],
}
