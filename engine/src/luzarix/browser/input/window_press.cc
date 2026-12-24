// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/window_press.h"

#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/input/window_focus.h"
#include "luzarix/browser/window/page_popups.h"
#include "ui/aura/window.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/views/controls/menu/menu_controller.h"
#include "ui/views/widget/widget.h"

namespace luzarix::input {

namespace {

using window::PagePopup;

bool IsMenu(const PagePopup& popup) {
  return popup.widget && window::IsPopupWindow(popup.widget->GetNativeWindow());
}

// The menu itself would hand the press on to the window of the desktop under
// the pointer, which is not one of ours.
void CloseMenuBeside(content::RenderWidgetHostView* page, gfx::Point screen) {
  bool open = false;
  for (const PagePopup& popup : window::OpenPopups(page)) {
    if (IsMenu(popup)) {
      if (popup.bounds.Contains(screen)) {
        return;
      }
      open = true;
    }
  }
  views::MenuController* const menu =
      open ? views::MenuController::GetActiveInstance() : nullptr;
  if (menu) {
    menu->Cancel(views::MenuController::ExitType::kAll);
  }
}

// Activates the window under |screen|, as the platform does before the press
// arrives: a popup that takes part in it, else the page's own.
void Activate(content::RenderWidgetHostView* page, gfx::Point screen) {
  views::Widget* pressed =
      views::Widget::GetTopLevelWidgetForNativeView(page->GetNativeView());
  for (const PagePopup& popup : window::OpenPopups(page)) {
    if (popup.bounds.Contains(screen)) {
      pressed = popup.widget;
    }
  }
  // Menus, suggestions and the page's own popup leave the active window as it
  // is.
  if (pressed) {
    ActivateWindow(pressed);
  }
}

}  // namespace

void PressWindows(content::RenderWidgetHostView* page, const gfx::Point& at) {
  const gfx::Point screen =
      at + page->GetViewBounds().origin().OffsetFromOrigin();
  CloseMenuBeside(page, screen);
  Activate(page, screen);
}

}  // namespace luzarix::input
