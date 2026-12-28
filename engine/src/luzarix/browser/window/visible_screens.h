// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_VISIBLE_SCREENS_H_
#define LUZARIX_BROWSER_WINDOW_VISIBLE_SCREENS_H_

#include <optional>
#include <vector>

#include "build/build_config.h"
#include "luzarix/core/device_model.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/size.h"

#if BUILDFLAG(IS_WIN)
#include "base/win/windows_types.h"

struct tagMINMAXINFO;
#endif

namespace display {
struct ScreenInfos;
}

// The screens of a visible host (row 4). Its windows are on the monitors of
// this computer, and the browser itself goes on seeing those: menus, dialogs
// and dragged windows are where the user has them. Only pages are told of the
// model's screens, and a window is never larger than the model's screen holds.
// Before the model is known, and in an offscreen host (model_screen.h), all of
// this leaves everything as it is. UI thread.
namespace luzarix::window {

void SetVisibleScreens(std::vector<core::ScreenModel> screens);

// Puts the model's screens in the place of the monitors in |infos|, which a
// page is told of (core::PageScreens). The scale stays the one the page is
// drawn with: the service starts the host with that of the model.
void DescribeForPage(display::ScreenInfos& infos);

// The largest outer size of a window in DIPs, of one in |fullscreen| or of any
// other; nullopt for no limit.
std::optional<gfx::Size> LargestWindow(bool fullscreen = false);

// |size| in DIPs, no larger than LargestWindow().
gfx::Size WithinModelScreen(const gfx::Size& size, bool fullscreen);

// The part of |view| that a page gets: its place in a maximised window or in
// one in |fullscreen|, in DIPs of that window, which may be larger than the
// model's screen. In fullscreen the page is in the middle.
gfx::Rect PageWithin(const gfx::Rect& view, bool fullscreen);

// |bounds| of a page's popup, moved to where the monitor shows it: the page
// placed it on the model's screen, which may be the larger one.
gfx::Rect OnMonitor(const gfx::Rect& bounds);

#if BUILDFLAG(IS_WIN)
// The frame of a maximised |window| in pixels, which Windows keeps outside the
// screen. It follows the monitor's own scale; Chrome's metrics follow the one
// the browser is drawn at, and the page would be narrower than the window.
int FrameOutside(HWND window);

// |bounds| of |window| in pixels as Chrome tells a page of them. A window that
// was maximised before it went to fullscreen still counts as maximised, and
// Chrome takes a frame off that is not there. A page expects that too: the
// frame of the model's scale, off the model's screen. Other windows keep
// |bounds|.
gfx::Rect FullscreenForPage(HWND window, const gfx::Rect& bounds);

// The size in pixels, without that frame, that Windows gives a maximised
// |window| which is to be no larger than |largest|. One that ends only a few
// pixels short of |work_area| fills it.
gfx::Size MaximisedSize(HWND window,
                        const gfx::Size& largest,
                        const gfx::Size& work_area);

// WM_GETMINMAXINFO of |window|: |largest| (LargestWindow() in pixels) and the
// frame around it are the most a window with a frame is maximised or dragged
// to.
void LimitWindow(HWND window, const gfx::Size& largest, tagMINMAXINFO& limits);
#endif

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_VISIBLE_SCREENS_H_
