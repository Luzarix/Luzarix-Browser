// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/dev/native_input.h"

#include <memory>
#include <tuple>

#include "base/logging.h"
#include "content/public/browser/render_view_host.h"
#include "content/public/browser/render_widget_host.h"
#include "content/public/browser/render_widget_host_iterator.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/visibility.h"
#include "content/public/browser/web_contents.h"
#include "ui/aura/env.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/events/event.h"
#include "ui/events/event_sink.h"
#include "ui/events/event_utils.h"
#include "ui/events/keycodes/keyboard_codes.h"
#include "ui/gfx/geometry/point.h"

namespace luzarix::dev {

namespace {

// The newest shown window host: an open popup or dialog, else the browser.
aura::WindowTreeHost* FocusedHost() {
  aura::WindowTreeHost* newest = nullptr;
  for (aura::WindowTreeHost* host :
       aura::Env::GetInstance()->window_tree_hosts()) {
    if (host->window()->IsVisible()) {
      newest = host;
    }
  }
  return newest;
}

void Send(aura::WindowTreeHost* host, ui::Event* event) {
  std::ignore = host->GetEventSink()->OnEventFromSource(event);
}

}  // namespace

// The view of the shown page: the main widget of a visible tab.
content::RenderWidgetHostView* ShownPageView() {
  std::unique_ptr<content::RenderWidgetHostIterator> hosts =
      content::RenderWidgetHost::GetRenderWidgetHosts();
  while (content::RenderWidgetHost* host = hosts->GetNextHost()) {
    content::RenderViewHost* view_host = content::RenderViewHost::From(host);
    content::WebContents* contents =
        view_host ? content::WebContents::FromRenderViewHost(view_host)
                  : nullptr;
    if (contents && contents->GetVisibility() == content::Visibility::VISIBLE &&
        contents->GetRenderWidgetHostView()) {
      return contents->GetRenderWidgetHostView();
    }
  }
  return nullptr;
}

void ClickPage(const base::ListValue& at, bool right) {
  content::RenderWidgetHostView* view = ShownPageView();
  aura::Window* page = view ? view->GetNativeView() : nullptr;
  if (!page || at.size() != 2) {
    LOG(ERROR) << "luzarix dev driver: no page to click";
    return;
  }
  gfx::Point point(at[0].GetInt(), at[1].GetInt());
  aura::Window* root = page->GetRootWindow();
  aura::Window::ConvertPointToTarget(page, root, &point);
  aura::WindowTreeHost* host = root->GetHost();
  host->ConvertDIPToPixels(&point);
  const int button =
      right ? ui::EF_RIGHT_MOUSE_BUTTON : ui::EF_LEFT_MOUSE_BUTTON;
  ui::MouseEvent move(ui::EventType::kMouseMoved, point, point,
                      ui::EventTimeForNow(), 0, 0);
  Send(host, &move);
  ui::MouseEvent press(ui::EventType::kMousePressed, point, point,
                       ui::EventTimeForNow(), button, button);
  Send(host, &press);
  ui::MouseEvent release(ui::EventType::kMouseReleased, point, point,
                         ui::EventTimeForNow(), button, button);
  Send(host, &release);
}

void PressKey(const std::string& name) {
  const ui::KeyboardCode code = name == "Escape"  ? ui::VKEY_ESCAPE
                                : name == "Enter" ? ui::VKEY_RETURN
                                                  : ui::VKEY_DOWN;
  aura::WindowTreeHost* host = FocusedHost();
  if (!host) {
    return;
  }
  ui::KeyEvent press(ui::EventType::kKeyPressed, code, ui::EF_NONE);
  Send(host, &press);
  ui::KeyEvent release(ui::EventType::kKeyReleased, code, ui::EF_NONE);
  Send(host, &release);
}

}  // namespace luzarix::dev
