"""The anchored edits of `screen/model-window.patch` (row 4): a new browser window without given bounds takes the
outer bounds and the maximised state of the model's window (outerWidth / outerHeight, screenX / screenY). Whether
bounds were given is read before the sizer fills `*bounds` in: `GetSavedWindowBoundsAndShowState` passes `*bounds`
itself as `specified_bounds`, so afterwards it is never empty."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/screen/model-window.patch"

EDITS = {
    "chrome/browser/ui/window_sizer/window_sizer.cc": [
        include_after("chrome/browser/ui/window_sizer/window_sizer.h", "luzarix/browser/hooks/window_source.h"),
        ("  // Pre-populate the window state with our default.\n  *show_state = GetWindowDefaultShowState(browser);\n",
         "  // Luzarix: read before `*bounds`, which `specified_bounds` may alias, is filled in.\n"
         "  const bool luzarix_given = !specified_bounds.IsEmpty();\n"
         "  // Pre-populate the window state with our default.\n"
         "  *show_state = GetWindowDefaultShowState(browser);\n"),
        ("  sizer.DetermineWindowBoundsAndShowState(specified_bounds, bounds, show_state);\n",
         "  sizer.DetermineWindowBoundsAndShowState(specified_bounds, bounds, show_state);\n"
         "  // Luzarix: a new window without given bounds takes the device model's window (row 4).\n"
         "  if (const auto window = luzarix::hooks::ModelWindowFor(\n"
         "          browser ? browser->GetProfile() : nullptr);\n"
         "      window && !luzarix_given) {\n"
         "    *bounds = gfx::Rect(window->x, window->y, window->width, window->height);\n"
         "    *show_state = window->maximized ? ui::mojom::WindowShowState::kMaximized\n"
         "                                    : ui::mojom::WindowShowState::kNormal;\n"
         "  }\n"),
    ],
    "chrome/browser/ui/window_sizer/BUILD.gn": [
        ('    ":window_sizer",\n    "//chrome/browser:browser_process",\n',
         '    ":window_sizer",\n    "//chrome/browser:browser_process",\n    "//luzarix/browser/hooks:window",\n'),
    ],
}
