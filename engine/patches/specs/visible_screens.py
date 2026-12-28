"""The anchored edits of `40-window/visible-screens.patch` (row 4): a page in a window on the desktop sees the screens of
the device model (`luzarix::window::DescribeForPage`); the browser's own windows and the page's popups go on seeing the
monitors. A window is no larger than the model's screen holds. Windows does not let a maximised window end a few pixels
above the taskbar and makes it as large as the work area, and a window in fullscreen covers the monitor: there the page
ends where the model's screen does, and says so of its window."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/40-window/visible-screens.patch"

HEADER = "luzarix/browser/window/visible_screens.h"
TARGET = "//luzarix/browser/window:visible_screens"
HOSTS = "content/browser/renderer_host/render_widget_host_view"
VIEWS = "ui/views"


def allowed_after(line: str) -> tuple[str, str]:
    """An include rule for the header after `line`."""
    return line, f'{line}  "+{HEADER}",\n'


EDITS = {
    f"{HOSTS}_base.cc": [
        include_after(f"{HOSTS}_base.h", HEADER),
        ("  screen_infos.system_cursor_size = system_cursor_size_;\n\n  return screen_infos;\n",
         "  screen_infos.system_cursor_size = system_cursor_size_;\n\n"
         "  // Luzarix: a page is told of the model's screens (row 4); its popup is a\n"
         "  // window of its own that has to find room on the monitor.\n"
         "  if (widget_type_ != WidgetType::kPopup) {\n"
         "    luzarix::window::DescribeForPage(screen_infos);\n  }\n\n"
         "  return screen_infos;\n"),
    ],
    f"{HOSTS}_aura.cc": [
        include_after(f"{HOSTS}_aura.h", HEADER),
        ("    screen_infos_.system_cursor_size = system_cursor_size_;\n",
         "    screen_infos_.system_cursor_size = system_cursor_size_;\n"
         "    luzarix::window::DescribeForPage(screen_infos_);  // Luzarix\n"),
        ("  gfx::Point relative_origin(rect.origin());\n\n",
         "  gfx::Point relative_origin(rect.origin());\n"
         "  // Luzarix: a page places its popup on the model's screen (row 4), of which\n"
         "  // the monitor may show a part only.\n"
         "  if (widget_type_ == WidgetType::kPopup) {\n"
         "    relative_origin = luzarix::window::OnMonitor(rect).origin();\n  }\n\n"),
        ("    // DIPs here.\n    bounds = display::Screen::Get()->ScreenToDIPRectInWindow(top_level, bounds);\n",
         "    // DIPs here.\n"
         "    // Luzarix: in fullscreen those of the model's screen (row 4).\n"
         "    bounds = luzarix::window::FullscreenForPage(hwnd, bounds);\n"
         "    bounds = display::Screen::Get()->ScreenToDIPRectInWindow(top_level, bounds);\n"
         "    // Luzarix: no larger than the model's screen holds (row 4). A window in\n"
         "    // fullscreen has no caption.\n"
         "    const bool fullscreen =\n"
         "        !(::GetWindowLong(hwnd, GWL_STYLE) & WS_CAPTION);\n"
         "    bounds.set_size(\n"
         "        luzarix::window::WithinModelScreen(bounds.size(), fullscreen));\n"),
    ],
    "content/browser/BUILD.gn": [('    "//ui/display",\n', f'    "{TARGET}",\n    "//ui/display",\n')],
    "content/browser/DEPS": [allowed_after('  "+components/embedder_support/switches.h",\n')],
    f"{VIEWS}/win/hwnd_message_handler.cc": [
        include_after(f"{VIEWS}/win/hwnd_message_handler.h", HEADER),
        ("    minmax_info->ptMaxTrackSize.x = max_window_size.width();\n"
         "    minmax_info->ptMaxTrackSize.y = max_window_size.height();\n  }\n",
         "    minmax_info->ptMaxTrackSize.x = max_window_size.width();\n"
         "    minmax_info->ptMaxTrackSize.y = max_window_size.height();\n  }\n"
         "  // Luzarix: a window is no larger than the model's screen holds (row 4).\n"
         "  if (const auto largest = luzarix::window::LargestWindow()) {\n"
         "    luzarix::window::LimitWindow(hwnd(), delegate_->DIPToScreenSize(*largest),\n"
         "                                 *minmax_info);\n  }\n"),
        ("      monitor, ::GetWindowLong(hwnd(), GWL_STYLE) & WS_CAPTION);\n"
         "  if (delegate_->GetClientAreaInsets(insets, frame_thickness)) {\n",
         "      monitor, ::GetWindowLong(hwnd(), GWL_STYLE) & WS_CAPTION);\n"
         "  // Luzarix: drawn at the model's scale, on a monitor with its own (row 4).\n"
         "  if (IsMaximized() && luzarix::window::LargestWindow()) {\n"
         "    frame_thickness = luzarix::window::FrameOutside(hwnd());\n  }\n"
         "  if (delegate_->GetClientAreaInsets(insets, frame_thickness)) {\n"),
        ("      gfx::Rect expected_maximized_bounds = work_area;\n",
         "      gfx::Rect expected_maximized_bounds = work_area;\n"
         "      // Luzarix: as WM_GETMINMAXINFO tells Windows.\n"
         "      if (const auto largest = luzarix::window::LargestWindow()) {\n"
         "        expected_maximized_bounds.set_size(luzarix::window::MaximisedSize(\n"
         "            hwnd(), delegate_->DIPToScreenSize(*largest),\n"
         "            work_area.size()));\n      }\n"),
    ],
    f"{VIEWS}/BUILD.gn": [
        ('      "//components/stylus_handwriting/win",\n      "//services/tracing/public/cpp",\n',
         f'      "//components/stylus_handwriting/win",\n      "{TARGET}",\n'
         '      "//services/tracing/public/cpp",\n'),
    ],
    f"{VIEWS}/DEPS": [allowed_after('  "+components/url_formatter",\n')],
    f"{VIEWS}/controls/webview/webview.cc": [
        (f'#include "{VIEWS}/controls/webview/webview.h"\n\n',
         f'#include "{VIEWS}/controls/webview/webview.h"\n\n#include "{HEADER}"  // Luzarix\n\n'),
        ("  gfx::Rect holder_bounds = GetContentsBounds();\n",
         "  gfx::Rect holder_bounds = GetContentsBounds();\n"
         "  // Luzarix: a page ends where the model's screen does (row 4), also where\n"
         "  // Windows makes the window larger.\n"
         "  const views::Widget* const widget = GetWidget();\n"
         "  if (widget && (widget->IsMaximized() || widget->IsFullscreen())) {\n"
         "    const gfx::Rect view = ConvertRectToWidget(holder_bounds);\n"
         "    const gfx::Rect page =\n"
         "        luzarix::window::PageWithin(view, widget->IsFullscreen());\n"
         "    holder_bounds =\n"
         "        gfx::Rect(holder_bounds.origin() + (page.origin() - view.origin()),\n"
         "                  page.size());\n  }\n"),
    ],
    f"{VIEWS}/controls/webview/BUILD.gn": [('    "//ipc",\n', f'    "//ipc",\n    "{TARGET}",\n')],
    f"{VIEWS}/controls/webview/DEPS": [allowed_after('  "+content/test/test_web_contents.h",\n')],
}
