"""The anchored edits of `40-window/file-dialogs.patch`: a page's file dialog is offered to the control endpoint before
Chrome opens it. The API answers it (lbc/1 `element.files`), and an offscreen host never opens one on the desktop."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/40-window/file-dialogs.patch"

EDITS = {
    "chrome/browser/file_select_helper.cc": [
        include_after("content/public/common/url_constants.h", "luzarix/browser/hooks/file_dialogs.h"),
        ("  if (actor::MaybeInterceptFileChooser(*render_frame_host, listener, params)) {\n    return;\n  }\n",
         "  if (actor::MaybeInterceptFileChooser(*render_frame_host, listener, params)) {\n    return;\n  }\n"
         "  // Luzarix: answered over the API; never on the desktop of an offscreen host.\n"
         "  if (luzarix::hooks::TakeFileDialog(render_frame_host, listener.get(),\n"
         "                                     params)) {\n    return;\n  }\n"),
    ],
    "chrome/browser/BUILD.gn": [
        ('    "//media/webrtc",\n    "//pdf:features",\n',
         '    "//media/webrtc",\n    "//luzarix/browser/hooks:file_dialogs",\n    "//pdf:features",\n'),
    ],
}
