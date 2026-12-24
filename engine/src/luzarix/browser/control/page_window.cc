// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_window.h"

#include <algorithm>
#include <utility>

#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/browser_window/public/profile_browser_collection.h"
#include "chrome/browser/ui/tabs/tab_enums.h"
#include "chrome/browser/ui/tabs/tab_strip_model.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/page_lookup.h"
#include "luzarix/browser/window/window_mode.h"
#include "ui/base/base_window.h"
#include "ui/display/display.h"
#include "ui/display/screen.h"
#include "ui/gfx/geometry/rect.h"

namespace luzarix::control {

void ListPages(PageCall call) {
  base::ListValue pages;
  ProfileBrowserCollection::GetForProfile(call.ctx->profile)
      ->ForEach([&](BrowserWindowInterface* window) {
        TabStripModel* strip = window->GetTabStripModel();
        for (int i = 0; i < strip->count(); ++i) {
          pages.Append(call.registry->BuildPageInfo(
              *call.ctx, strip->GetWebContentsAt(i),
              i == strip->active_index()));
        }
        return true;
      });
  std::move(call.reply).Run(base::DictValue().Set("pages", std::move(pages)));
}

void ClosePage(PageCall call) {
  TabStripModel* strip =
      FindPageWindow(*call.ctx, call.page)->GetTabStripModel();
  // `beforeunload` runs; a dialog it opens is reported as `dialog.opened`.
  strip->CloseWebContentsAt(strip->GetIndexOfWebContents(call.page),
                            TabCloseTypes::CLOSE_USER_GESTURE |
                                TabCloseTypes::CLOSE_CREATE_HISTORICAL_TAB);
  std::move(call.reply).Run(base::DictValue());
}

void ActivatePage(PageCall call) {
  BrowserWindowInterface* window = FindPageWindow(*call.ctx, call.page);
  TabStripModel* strip = window->GetTabStripModel();
  strip->ActivateTabAt(strip->GetIndexOfWebContents(call.page));
  // A shown window would take the focus from the user's desktop.
  if (window::IsOffscreen()) {
    window->GetWindow()->Activate();
  }
  std::move(call.reply)
      .Run(call.registry->BuildPageInfo(*call.ctx, call.page, true));
}

void ResizePage(PageCall call) {
  ui::BaseWindow* window = FindPageWindow(*call.ctx, call.page)->GetWindow();
  if (window->IsMaximized() || window->IsFullscreen()) {
    window->Restore();
  }
  gfx::Rect bounds = window->GetBounds();
  const gfx::Rect area =
      display::Screen::Get()->GetDisplayMatching(bounds).work_area();
  bounds.set_size(gfx::Size(call.params->FindInt("width").value_or(0),
                            call.params->FindInt("height").value_or(0)));
  bounds.AdjustToFit(area);
  window->SetBounds(bounds);
  bounds = window->GetBounds();
  base::DictValue out;
  out.Set("width", bounds.width());
  out.Set("height", bounds.height());
  content::RenderWidgetHostView* view = call.page->GetRenderWidgetHostView();
  const gfx::Size inner = view ? view->GetViewBounds().size() : gfx::Size();
  out.Set("inner_width", inner.width());
  out.Set("inner_height", inner.height());
  std::move(call.reply).Run(std::move(out));
}

}  // namespace luzarix::control
