// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/window_focus.h"

#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/render_widget_host.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/input/view_host.h"
#include "luzarix/browser/window/page_popups.h"
#include "luzarix/browser/window/window_mode.h"
#include "ui/aura/client/focus_client.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/ime/input_method.h"
#include "ui/views/widget/widget.h"

namespace luzarix::input {

namespace {

// A window that is not active has no focused window inside.
bool HasFocusInside(aura::WindowTreeHost* host) {
  aura::client::FocusClient* const focus =
      aura::client::GetFocusClient(host->window());
  return focus && focus->GetFocusedWindow();
}

}  // namespace

bool IsWindowActive(const views::Widget* widget) {
  return HasFocusInside(widget->GetNativeWindow()->GetHost());
}

void ActivateWindow(views::Widget* widget) {
  if (window::IsOffscreen() && widget->CanActivate() &&
      !IsWindowActive(widget)) {
    widget->Activate();
  }
}

aura::WindowTreeHost* KeyboardHost(content::RenderWidgetHostView* page) {
  aura::WindowTreeHost* const own = HostOf(page);
  if (!own || HasFocusInside(own)) {
    return own;
  }
  views::Widget* const browser =
      views::Widget::GetTopLevelWidgetForNativeView(page->GetNativeView());
  if (!browser) {
    return own;
  }
  for (const views::Widget* widget : window::OwnedWindows(browser)) {
    if (widget->IsVisible() && IsWindowActive(widget)) {
      return widget->GetNativeWindow()->GetHost();
    }
  }
  ActivateWindow(browser);
  return own;
}

void ReturnPageFocus(content::WebContents* page) {
  content::RenderWidgetHostView* const view = page->GetRenderWidgetHostView();
  aura::WindowTreeHost* const host = HostOf(view);
  if (!host || !view->HasFocus()) {
    return;
  }
  view->GetRenderWidgetHost()->Focus();
  // Travels apart from the focus: without it the "not active" of the moment the
  // dialog opened, read by the page after the focus, would be the last word.
  // Frames of other sites have a widget of their own.
  page->GetPrimaryMainFrame()->ForEachRenderFrameHost(
      [](content::RenderFrameHost* frame) {
        frame->GetRenderWidgetHost()->SetActive(true);
      });
  host->GetInputMethod()->SetFocusedTextInputClient(view->GetTextInputClient());
}

}  // namespace luzarix::input
