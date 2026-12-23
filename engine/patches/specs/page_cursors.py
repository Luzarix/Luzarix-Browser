"""The anchored edits of `50-capture/page-cursors.patch`: the cursor a page shows is told to the engine
(`luzarix::hooks::PageShowsCursor`), which reports it to embedding applications: it is not part of the frames."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/50-capture/page-cursors.patch"

EDITS = {
    "content/browser/renderer_host/render_widget_host_view_aura.cc": [
        include_after("components/input/cursor_manager.h", "luzarix/browser/hooks/page_cursors.h"),
        ("void RenderWidgetHostViewAura::DisplayCursor(const ui::Cursor& cursor) {\n",
         "void RenderWidgetHostViewAura::DisplayCursor(const ui::Cursor& cursor) {\n"
         "  luzarix::hooks::PageShowsCursor(window_, cursor.type());  // Luzarix\n"),
    ],
}
