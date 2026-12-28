// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/window_focus.h"

#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/render_widget_host.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/visibility.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/input/view_host.h"
#include "luzarix/browser/window/page_popups.h"
#include "luzarix/browser/window/window_activation.h"
#include "ui/aura/client/focus_client.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/ime/input_method.h"
#include "ui/views/controls/webview/webview.h"
#include "ui/views/view.h"
#include "ui/views/view_utils.h"
#include "ui/views/widget/widget.h"

namespace luzarix::input {

namespace {

// A window that is not active has no focused window inside.
bool HasFocusInside(aura::WindowTreeHost* host) {
  aura::client::FocusClient* const focus =
      aura::client::GetFocusClient(host->window());
  return focus && focus->GetFocusedWindow();
}

window::WindowId HandleOf(const views::Widget* widget) {
  return reinterpret_cast<window::WindowId>(
      widget->GetNativeWindow()->GetHost()->GetAcceleratedWidget());
}

// Null for a page in the background, which stands in no window.
views::Widget* WindowOf(content::WebContents* page) {
  return views::Widget::GetTopLevelWidgetForNativeView(page->GetNativeView());
}

// The part of the browser window that shows |page|.
views::View* PartOfPage(views::View* under, const content::WebContents* page) {
  if (const auto* const shown = views::AsViewClass<views::WebView>(under);
      shown && shown->web_contents() == page) {
    return under;
  }
  for (views::View* const child : under->children()) {
    if (views::View* const found = PartOfPage(child, page)) {
      return found;
    }
  }
  return nullptr;
}

// The browser window keeps its own note of the part that has the focus: what
// opens next over the page (the find bar, a permission question) gives the
// focus back to that part when it closes.
void NoteFocus(content::WebContents* page) {
  views::Widget* const browser = WindowOf(page);
  views::View* const part =
      browser ? PartOfPage(browser->GetRootView(), page) : nullptr;
  if (part) {
    part->RequestFocus();
  }
}

}  // namespace

bool IsWindowActive(const views::Widget* widget) {
  return HasFocusInside(widget->GetNativeWindow()->GetHost());
}

void ActivateWindow(views::Widget* widget) {
  window::AllTopWindows().ProgramActs(HandleOf(widget));
  if (widget->CanActivate() && !IsWindowActive(widget)) {
    widget->Activate();
  }
}

bool AttendPage(content::WebContents* page) {
  views::Widget* const browser = WindowOf(page);
  if (!browser) {
    return false;
  }
  const bool unseen = page->GetVisibility() != content::Visibility::VISIBLE;
  window::AllTopWindows().ProgramActs(HandleOf(browser));
  if (!unseen || page->GetVisibility() != content::Visibility::VISIBLE) {
    return false;
  }
  ActivateWindow(browser);
  return true;
}

void TakePointer(content::WebContents* page) {
  if (const views::Widget* const browser = WindowOf(page)) {
    window::AllTopWindows().ProgramPoints(HandleOf(browser));
  }
}

void ActivatePage(content::WebContents* page) {
  if (views::Widget* const browser = WindowOf(page)) {
    ActivateWindow(browser);
  }
}

void ActInPage(content::WebContents* page) {
  views::Widget* const browser = WindowOf(page);
  if (browser && !AttendPage(page) &&
      !window::AllTopWindows().HasActive(HandleOf(browser))) {
    ActivateWindow(browser);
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
  NoteFocus(page);
}

}  // namespace luzarix::input
