"""The anchored edits of `40-window/attended-windows.patch`: a window on the desktop that a program works in is in sight
and active for its pages, whatever the desktop has over it (`luzarix/core/window/top_windows.h`).

Chrome tells a page the truth: another program is in front, the window is covered or minimised. No person presses in
such a window, so each press of a program would give it away; into a minimised window none arrives at all. And Chrome
asks Windows for the foreground with every press on a page, which takes the focus from what the computer's user does.
From a program's first act until a person presses in one of the profile's windows, `HWNDMessageHandler` therefore asks
`AllTopWindows()` which window is active, keeps the place a window had before it was minimised, and hands a loss of the
activation on to nobody; the computer's mouse passes over a window in which the program moves one of its own. What
the program opens meanwhile - a list, a menu, a question, a window - comes up over its own window, not over what the
user has in front, and a window it makes larger, smaller or as wide as the screen stays under it. The first window of a profile still opens in front, as Windows lets it."""

PATCH = "luzarix/40-window/attended-windows.patch"

ATTENDED = "luzarix/browser/window/attended_window.h"
ACTIVATION = "luzarix/browser/window/window_activation.h"
IN_PLACE = "luzarix/browser/window/shown_in_place.h"
TARGET = "//luzarix/browser/window:attended"
WIDGET = "ui/views/widget/desktop_aura/desktop_native_widget_aura.cc"
HANDLER = "ui/views/win/hwnd_message_handler"
HOST = "ui/aura/window_tree_host"
VIEW = "content/browser/renderer_host/render_widget_host_view_aura.cc"
ALL = "luzarix::window::AllTopWindows()"

PERSON = ("  // Luzarix: a person works here now.\n"
          "  if (luzarix::window::IsPersonsPress(message, w_param)) {\n"
          f"    {ALL}.PersonActs(Handle());\n"
          "    if (IsDestroyed()) {\n      return 0;\n    }\n  }\n\n")
BACK = "  luzarix::window::ComeBackUnseen(hwnd());  // Luzarix\n\n"
STAYS = ("  // Luzarix: not over what the user has in front.\n"
         "  const luzarix::window::StaysInPlace stays(hwnd());\n\n")
PASSING = ("  // Luzarix: a window with a program's mouse has no second one.\n"
           "  if (luzarix::window::IsPassingBy(hwnd(), message)) {\n    return 0;\n  }\n\n")
MOUSE = ("LRESULT HWNDMessageHandler::HandleMouseEventInternal(UINT message,\n"
         "                                                     WPARAM w_param,\n"
         "                                                     LPARAM l_param,\n"
         "                                                     bool track_mouse) {\n")


def begins(function: str) -> tuple[str, str]:
    """The edit that asks at the beginning of a function whether a person pressed something."""
    return function, function + PERSON


TOP_WINDOW = f"""
// Luzarix: luzarix::window::TopWindow.

luzarix::window::WindowId HWNDMessageHandler::Handle() const {{
  return reinterpret_cast<luzarix::window::WindowId>(hwnd());
}}

bool HWNDMessageHandler::MayBeActive() const {{
  return IsVisible() && IsTopLevelWindow(hwnd()) && delegate_->CanActivate();
}}

bool HWNDMessageHandler::IsActiveOnDesktop() const {{
  return ::GetActiveWindow() == hwnd();
}}

void HWNDMessageHandler::TellActive(bool active) {{
  delegate_->HandleActivationChanged(active);
}}

void HWNDMessageHandler::TellAttended(bool attended) {{
  luzarix::window::KeepInSight(hwnd(), attended);
  if (IsMinimized()) {{
    if (attended) {{
      // Back at its place (PlaceKept()).
      ClientAreaSizeChanged();
      delegate_->HandleMove();
    }}
    delegate_->HandleWindowMinimizedOrRestored(/*restored=*/attended);
  }}
}}
"""

EDITS = {
    f"{HANDLER}.cc": [
        ('#include "base/win/win_util.h"\n',
         f'#include "base/win/win_util.h"\n#include "{ATTENDED}"  // Luzarix\n'
         f'#include "{IN_PLACE}"  // Luzarix\n'),
        ("HWNDMessageHandler::~HWNDMessageHandler() {\n",
         f"HWNDMessageHandler::~HWNDMessageHandler() {{\n  {ALL}.Remove(*this);  // Luzarix\n\n"),
        ("void HWNDMessageHandler::CloseNow() {\n",
         "void HWNDMessageHandler::CloseNow() {\n"
         "  // Luzarix: the next window gets active when the active one goes.\n"
         "  auto alive = msg_handler_weak_factory_.GetWeakPtr();\n"
         f"  {ALL}.Close(*this);\n  if (!alive) {{\n    return;\n  }}\n\n"),
        ("gfx::Rect HWNDMessageHandler::GetWindowBoundsInScreen() const {\n",
         "gfx::Rect HWNDMessageHandler::GetWindowBoundsInScreen() const {\n"
         "  // Luzarix: where a minimized window is for the program that works in it.\n"
         "  if (const auto place = luzarix::window::PlaceKept(hwnd())) {\n"
         "    return place->window;\n  }\n"),
        ("gfx::Rect HWNDMessageHandler::GetClientAreaBoundsInScreen() const {\n",
         "gfx::Rect HWNDMessageHandler::GetClientAreaBoundsInScreen() const {\n"
         "  // Luzarix: as GetWindowBoundsInScreen().\n"
         "  if (const auto place = luzarix::window::PlaceKept(hwnd())) {\n"
         "    return place->client;\n  }\n"),
        ("gfx::Rect HWNDMessageHandler::GetClientAreaBounds() const {\n  if (IsMinimized()) {\n",
         "gfx::Rect HWNDMessageHandler::GetClientAreaBounds() const {\n"
         "  if (IsMinimized() &&\n"
         "      !luzarix::window::PlaceKept(hwnd())) {  // Luzarix\n"),
        ("  TRACE_EVENT0(\"views\", \"HWNDMessageHandler::Show\");\n",
         "  TRACE_EVENT0(\"views\", \"HWNDMessageHandler::Show\");\n\n"
         "  // Luzarix: what a program opens comes up over its own window, not over all.\n"
         f"  {ALL}.Add(*this);\n"
         "  const bool in_place =\n"
         "      show_state != ui::mojom::WindowShowState::kMaximized &&\n"
         "      show_state != ui::mojom::WindowShowState::kMinimized &&\n"
         "      show_state != ui::mojom::WindowShowState::kFullscreen &&\n"
         "      luzarix::window::ShowInPlace(hwnd());\n"
         "  base::AutoReset<bool> showing(&is_showing_, !in_place);\n"),
        ("    ::ShowWindow(hwnd(), native_show_state);\n    // When launched from certain programs",
         "    if (!in_place) {  // Luzarix\n      ::ShowWindow(hwnd(), native_show_state);\n    }\n"
         "    // When launched from certain programs"),
        ("  if (native_show_state == SW_SHOWNORMAL ||\n      native_show_state == SW_SHOWMAXIMIZED) {\n"
         "    Activate();\n  }\n",
         "  if (native_show_state == SW_SHOWNORMAL ||\n      native_show_state == SW_SHOWMAXIMIZED) {\n"
         "    Activate();\n  }\n"
         "  // Luzarix: Windows does not activate every window that asks for it.\n"
         "  if (native_show_state != SW_SHOWNA &&\n"
         "      native_show_state != SW_SHOWNOACTIVATE &&\n"
         "      native_show_state != SW_SHOWMINIMIZED) {\n"
         "    ActivateAttended();\n  }\n"),
        ("void HWNDMessageHandler::SetBounds(const gfx::Rect& bounds_in_pixels,\n"
         "                                   bool force_size_changed) {\n",
         "void HWNDMessageHandler::SetBounds(const gfx::Rect& bounds_in_pixels,\n"
         "                                   bool force_size_changed) {\n" + BACK),
        ("void HWNDMessageHandler::SetFullscreen(bool fullscreen,\n"
         "                                       int64_t target_display_id) {\n",
         "void HWNDMessageHandler::SetFullscreen(bool fullscreen,\n"
         "                                       int64_t target_display_id) {\n" + BACK),
        ("void HWNDMessageHandler::Maximize() {\n", "void HWNDMessageHandler::Maximize() {\n" + STAYS),
        ("void HWNDMessageHandler::Restore() {\n", "void HWNDMessageHandler::Restore() {\n" + STAYS),
        ("void HWNDMessageHandler::Activate() {\n",
         "bool HWNDMessageHandler::ActivateAttended() {\n"
         f"  if (!{ALL}.IsAttended(Handle())) {{\n    return false;\n  }}\n"
         "  if (delegate_->CanActivate() && IsTopLevelWindow(hwnd())) {\n"
         f"    {ALL}.Activate(*this);\n  }}\n  return true;\n}}\n\n"
         "void HWNDMessageHandler::Activate() {\n"
         "  // Luzarix: a program gets on without the foreground of the desktop.\n"
         "  if (!is_showing_ && ActivateAttended()) {\n    return;\n  }\n\n"),
        ("void HWNDMessageHandler::Deactivate() {\n",
         "void HWNDMessageHandler::Deactivate() {\n"
         f"  if ({ALL}.IsAttended(Handle())) {{  // Luzarix\n"
         f"    {ALL}.Deactivate(*this);\n    return;\n  }}\n\n"),
        ("bool HWNDMessageHandler::IsActive() const {\n  return ::GetActiveWindow() == hwnd();\n}\n",
         "bool HWNDMessageHandler::IsActive() const {\n"
         f"  if ({ALL}.IsAttended(Handle())) {{  // Luzarix\n"
         f"    return {ALL}.IsActive(Handle());\n  }}\n"
         "  return ::GetActiveWindow() == hwnd();\n}\n" + TOP_WINDOW),
        ("  if (delegate_->CanActivate()) {\n    delegate_->HandleActivationChanged(active);\n",
         "  if (delegate_->CanActivate()) {\n"
         "    // Luzarix: not when a program works here while another one is in front.\n"
         f"    if ({ALL}.FollowDesktop(*this, active)) {{\n"
         "      delegate_->HandleActivationChanged(active);\n    }\n"),
        ("  if (DidMinimizedChange(last_size_param_, param) && IsTopLevelWindow(hwnd())) {\n",
         "  if (DidMinimizedChange(last_size_param_, param) && IsTopLevelWindow(hwnd()) &&\n"
         "      !luzarix::window::PlaceKept(hwnd())) {  // Luzarix: in sight\n"
         "    if (param != SIZE_MINIMIZED) {\n      luzarix::window::RevealOver(hwnd());\n    }\n"),
        ("  TRACE_EVENT0(\"ui\", \"HWNDMessageHandler::OnWindowPosChanged\");\n\n",
         "  TRACE_EVENT0(\"ui\", \"HWNDMessageHandler::OnWindowPosChanged\");\n\n"
         "  luzarix::window::NotePlace(hwnd());  // Luzarix\n"),
        ("  } else if (window_pos->flags & SWP_HIDEWINDOW) {\n",
         "  } else if (window_pos->flags & SWP_HIDEWINDOW) {\n"
         "    luzarix::window::LeaveWhenHidden(Handle());  // Luzarix\n"),
        begins("LRESULT HWNDMessageHandler::OnKeyEvent(UINT message,\n"
               "                                       WPARAM w_param,\n"
               "                                       LPARAM l_param) {\n"),
        begins("LRESULT HWNDMessageHandler::OnPointerEvent(UINT message,\n"
               "                                           WPARAM w_param,\n"
               "                                           LPARAM l_param) {\n"),
        (MOUSE, MOUSE + PERSON + PASSING),
    ],
    f"{HANDLER}.h": [
        ('#include "base/win/win_util.h"\n',
         f'#include "base/win/win_util.h"\n#include "{ACTIVATION}"  // Luzarix\n'),
        ("                                        public ui::AXFragmentRootDelegateWin {\n",
         "                                        public ui::AXFragmentRootDelegateWin,\n"
         "                                        public luzarix::window::TopWindow {\n"),
        ("  void DestroyHandler();\n",
         "  void DestroyHandler();\n\n"
         "  // Luzarix: luzarix::window::TopWindow:\n"
         "  luzarix::window::WindowId Handle() const override;\n"
         "  bool MayBeActive() const override;\n"
         "  bool IsActiveOnDesktop() const override;\n"
         "  void TellActive(bool active) override;\n"
         "  void TellAttended(bool attended) override;\n"),
        ("  bool delete_pending_ = false;\n",
         "  bool delete_pending_ = false;\n\n"
         "  // Luzarix: activates the window without the desktop, if a program works in\n"
         "  // it. Returns whether one does.\n"
         "  bool ActivateAttended();\n\n"
         "  // Luzarix: Show() is running; a window that opens may come to the front.\n"
         "  bool is_showing_ = false;\n"),
    ],
    f"{HOST}.cc": [
        ("  auto state = video_capture_count_for_occlusion_tracking_ > 0\n"
         "                   ? Window::OcclusionState::VISIBLE\n"
         "                   : raw_occlusion_state;\n"
         "  auto occluded_region = video_capture_count_for_occlusion_tracking_ > 0\n"
         "                             ? SkRegion()\n"
         "                             : raw_occluded_region;\n",
         "  // Luzarix: also for a program that works in the window.\n"
         "  const bool in_sight = video_capture_count_for_occlusion_tracking_ > 0 ||\n"
         "                        (in_sight_ && window() && window()->IsVisible());\n"
         "  auto state =\n      in_sight ? Window::OcclusionState::VISIBLE : raw_occlusion_state;\n"
         "  auto occluded_region = in_sight ? SkRegion() : raw_occluded_region;\n"),
        ("void WindowTreeHost::DecrementVideoCaptureCountForOcclusionTracking() {\n",
         "void WindowTreeHost::SetInSight(bool in_sight) {  // Luzarix\n"
         "  in_sight_ = in_sight;\n"
         "  // A person has pressed, and nobody presses in a covered window: what Windows\n"
         "  // said last is out of date. It says soon how it is.\n"
         "  if (!in_sight && raw_occlusion_state_ == Window::OcclusionState::OCCLUDED) {\n"
         "    raw_occlusion_state_ = Window::OcclusionState::UNKNOWN;\n  }\n"
         "  SetNativeWindowOcclusionState(raw_occlusion_state_, raw_occluded_region_);\n}\n\n"
         "void WindowTreeHost::DecrementVideoCaptureCountForOcclusionTracking() {\n"),
    ],
    f"{HOST}.h": [
        ("  const SkRegion& GetNativeOccludedRegion() const { return occluded_region_; }\n",
         "  const SkRegion& GetNativeOccludedRegion() const { return occluded_region_; }\n\n"
         "  // Luzarix: whether the window counts as visible whatever covers it.\n"
         "  void SetInSight(bool in_sight);\n"),
        ("  int video_capture_count_for_occlusion_tracking_ = 0;\n",
         "  int video_capture_count_for_occlusion_tracking_ = 0;\n\n"
         "  bool in_sight_ = false;  // Luzarix\n"),
    ],
    "ui/aura/native_window_occlusion_tracker_win.cc": [
        ("    if (::IsIconic(hwnd)) {\n"
         "      root_window_pair.second.occlusion_state = Window::OcclusionState::HIDDEN;\n",
         "    if (::IsIconic(hwnd)) {\n"
         "      root_window_pair.second.occlusion_state = Window::OcclusionState::HIDDEN;\n"
         "      // Luzarix: a window that counts as seen is not shown again when it is\n"
         "      // back from the taskbar, so nothing would register the hooks again.\n"
         "      should_unregister_event_hooks = false;\n"),
    ],
    WIDGET: [
        ('#include "build/build_config.h"\n', '#include "build/build_config.h"\n'
         f'#include "{ACTIVATION}"  // Luzarix\n'),
        ("    top_level_handler->top_level_widget_->SetFullscreen(full_screen);\n",
         "    // Luzarix: whose popup it is.\n"
         "    luzarix::window::NoteOwner(\n"
         "        reinterpret_cast<luzarix::window::WindowId>(\n"
         "            top_level_handler->top_level_widget_->GetNativeView()\n"
         "                ->GetHost()\n"
         "                ->GetAcceleratedWidget()),\n"
         "        reinterpret_cast<luzarix::window::WindowId>(\n"
         "            context->GetHost()->GetAcceleratedWidget()));\n"
         "    top_level_handler->top_level_widget_->SetFullscreen(full_screen);\n"),
    ],
    "ui/views/BUILD.gn": [
        ('      "//services/tracing/public/cpp",\n      "//third_party/iaccessible2",\n      "//third_party/wtl",\n',
         '      "//services/tracing/public/cpp",\n      "//third_party/iaccessible2",\n      "//third_party/wtl",\n'
         f'      "{TARGET}",\n'),
    ],
    "ui/views/DEPS": [('  "+ui/lottie",\n', f'  "+ui/lottie",\n  "+{ATTENDED}",\n  "+{IN_PLACE}",\n')],
    VIEW: [
        ('#include "ui/gfx/win/gdi_util.h"\n',
         f'#include "ui/gfx/win/gdi_util.h"\n#include "{ATTENDED}"  // Luzarix\n'),
        ("    RECT window_rect = {0};\n    HWND hwnd = host->GetAcceleratedWidget();\n"
         "    ::GetWindowRect(hwnd, &window_rect);\n    bounds = gfx::Rect(window_rect);\n",
         "    HWND hwnd = host->GetAcceleratedWidget();\n"
         "    // Luzarix: a minimized window a program works in is where it was.\n"
         "    const luzarix::window::WindowPlace place = luzarix::window::PlaceOf(hwnd);\n"
         "    bounds = place.window;\n"),
        ("    if (::IsZoomed(hwnd)) {\n", "    if (place.maximised) {  // Luzarix\n"),
    ],
    "content/browser/BUILD.gn": [
        ('      "//components/tracing:tracing_etw",\n      "//ui/base/ime/win",\n',
         f'      "//components/tracing:tracing_etw",\n      "{TARGET}",\n      "//ui/base/ime/win",\n'),
    ],
    "content/browser/DEPS": [('  "+ui/aura_extra",\n', f'  "+ui/aura_extra",\n  "+{ATTENDED}",\n')],
}
