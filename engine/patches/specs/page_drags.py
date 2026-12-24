"""The anchored edits of `60-input/page-drags.patch`: a drag the API's pointer starts in a page runs in the engine
(`luzarix::input::PageDrag` is the window's drag-and-drop client then), and the page is told the API's pointer, never
the computer's cursor."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/60-input/page-drags.patch"
CURSOR = "display::Screen::Get()->GetCursorScreenPoint()"
POINTER = "luzarix::hooks::DragPointer(\n      display::Screen::Get()->GetCursorScreenPoint())"

EDITS = {
    "content/browser/web_contents/web_contents_view_aura.cc": [
        include_after("content/browser/web_contents/web_contents_view_aura.h", "luzarix/browser/hooks/page_drags.h"),
        ("          !env->ConsumeLeftMousePressForDrag(content_native_view)) {\n",
         "          // Luzarix: the platform does not know the button of the API.\n"
         "          !luzarix::hooks::DragsInside(root_window) &&\n"
         "          !env->ConsumeLeftMousePressForDrag(content_native_view)) {\n"),
        (f"    screen_loc = gfx::PointF({CURSOR});\n",
         "    screen_loc = gfx::PointF(luzarix::hooks::DragPointer(\n"
         "        display::Screen::Get()->GetCursorScreenPoint()));\n"),
        (f"  CHECK(transformed_pt.has_value(), base::NotFatalUntil::M158);\n  gfx::PointF screen_pt({CURSOR});\n",
         f"  CHECK(transformed_pt.has_value(), base::NotFatalUntil::M158);\n  gfx::PointF screen_pt({POINTER});\n"),
        (f"  CHECK(transformed_pt.has_value(), base::NotFatalUntil::M158);\n\n  gfx::PointF screen_pt({CURSOR});\n",
         f"  CHECK(transformed_pt.has_value(), base::NotFatalUntil::M158);\n\n  gfx::PointF screen_pt({POINTER});\n"),
    ],
}
