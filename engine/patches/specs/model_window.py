"""The anchored edits of `screen/model-window.patch` (row 4): the first window of a profile takes the outer bounds and
the maximised state of the model's window (outerWidth / outerHeight, screenX / screenY). Every later one is placed by
Chrome itself, beside the window before it: a page reads the size of a popup it opened without one. The size of a
window that is restored, and of a popup, follows from the model's screen as it follows from the monitor in Chrome."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/screen/model-window.patch"

SAVED = "    // See if there's saved placement information.\n    if (GetSavedWindowBounds(bounds, show_state)) {\n"
DEFAULT = "  gfx::Rect work_area = display.work_area();\n\n  // The default size is either some reasonably wide width"
SCREEN = "  gfx::Rect screen_size = display::Screen::Get()->GetPrimaryDisplay().bounds();\n  double width_to_height ="

EDITS = {
    "chrome/browser/ui/window_sizer/window_sizer.cc": [
        include_after("chrome/browser/ui/window_sizer/window_sizer.h", "luzarix/browser/hooks/window_source.h"),
        (SAVED,
         "    // Luzarix: the first window of a profile is the device model's (row 4). A\n"
         "    // maximised one is restored to the size Chrome gives a new window.\n"
         "    if (const auto model = luzarix::hooks::ModelWindowFor(\n"
         "            browser_ ? browser_->GetProfile() : nullptr);\n"
         "        model &&\n"
         "        browser_->GetType() == BrowserWindowInterface::Type::TYPE_NORMAL) {\n"
         "      *bounds = model->maximized\n"
         "                    ? GetDefaultWindowBounds(GetDisplayForNewWindow())\n"
         "                    : model->bounds;\n"
         "      *show_state = model->maximized ? ui::mojom::WindowShowState::kMaximized\n"
         "                                     : ui::mojom::WindowShowState::kNormal;\n"
         "      return;\n"
         "    }\n" + SAVED),
        (DEFAULT,
         "  gfx::Rect work_area = display.work_area();\n"
         "  // Luzarix: as on the model's screen, as far as the monitor holds it.\n"
         "  const auto luzarix_model = luzarix::hooks::ModelWindowFor(\n"
         "      browser_ ? browser_->GetProfile() : nullptr);\n"
         "  if (luzarix_model) {\n"
         "    gfx::Size size = work_area.size();\n"
         "    size.SetToMin(luzarix_model->available);\n"
         "    work_area.set_size(size);\n"
         "  }\n\n  // The default size is either some reasonably wide width"),
        (SCREEN,
         "  gfx::Rect screen_size = display::Screen::Get()->GetPrimaryDisplay().bounds();\n"
         "  if (luzarix_model) {  // Luzarix\n"
         "    screen_size.set_size(luzarix_model->screen);\n"
         "  }\n"
         "  double width_to_height ="),
    ],
    "chrome/browser/ui/window_sizer/BUILD.gn": [
        ('    ":window_sizer",\n    "//chrome/browser:browser_process",\n',
         '    ":window_sizer",\n    "//chrome/browser:browser_process",\n    "//luzarix/browser/hooks:window",\n'),
    ],
}
