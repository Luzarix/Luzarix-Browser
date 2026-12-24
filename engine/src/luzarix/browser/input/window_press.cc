// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/window_press.h"

#include <vector>

#include "content/public/browser/render_widget_host_view.h"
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

void Activate(content::RenderWidgetHostView* page, gfx::Point screen) {
  views::Widget* pressed = nullptr;
  bool own_popup = false;
  std::vector<views::Widget*> active;
  for (const PagePopup& popup : window::OpenPopups(page)) {
    if (popup.bounds.Contains(screen)) {
      pressed = popup.widget;
      own_popup = !popup.widget;
    }
    if (popup.widget && popup.widget->IsActive()) {
      active.push_back(popup.widget);
    }
  }
  // Menus and suggestions leave the active window as it is.
  if (own_popup || (pressed && !pressed->CanActivate())) {
    return;
  }
  bool left = false;
  for (views::Widget* widget : active) {
    if (widget != pressed) {
      widget->Deactivate();
      left = true;
    }
  }
  if (pressed) {
    // Again, it would take the focus from what has it inside.
    if (!pressed->IsActive()) {
      pressed->Activate();
    }
  } else if (left) {
    // The browser's window never stopped being active - the page keeps its
    // focus -, but what waits for that, as the popup of an extension does,
    // learns of it.
    views::Widget::GetTopLevelWidgetForNativeView(page->GetNativeView())
        ->OnNativeWidgetActivationChanged(/*active=*/true);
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
